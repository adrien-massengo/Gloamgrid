//! Balance-measurement harness: a competent heuristic bot plays seeded games and the results are
//! aggregated per (crew, difficulty) group.
//!
//! Usage: `cargo run -p gloam_core --release --example balance -- [--seeds N] [--json]
//!         [--cap N] [--threads N] [--base N]`
//!
//! Everything is deterministic: each game depends only on (group, seed); worker threads only
//! change the order in which independent games finish, and results are aggregated in job order.
//!
//! Killing-blow method: the moment the whole party is dead we scan the game log backwards from
//! the last "X is dead." line for the nearest tone-Bad line of the form "<Enemy>'s <attack> hits
//! <hero> for N". The text before "'s " is the killer. If none is found (toxin, backlash,
//! traps, ...) the death is bucketed as "(effect) fighting <first living enemy>" or "(effect)".

use gloam_core::combat::{CombatAction, CombatResult, Turn};
use gloam_core::dungeon::{Dir, Exit, Pos};
use gloam_core::game::{
    Action, Choice, Difficulty, Game, InvSlot, Phase, RuleOptions, Tone, UnlockMethod,
};
use gloam_core::hero::{Archetype, Hero};
use gloam_core::items::{Item, ItemKind, Potion, Sigil, Slot, Weapon};
use gloam_core::rng::{Dice, Rng};
use gloam_core::stats::Ability;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::panic::AssertUnwindSafe;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------------------------
// Configuration and groups
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Solo(Archetype),
    Crew,
}

#[derive(Clone, Copy, Debug)]
struct Group {
    mode: Mode,
    diff: Difficulty,
}

impl Group {
    fn label(&self) -> String {
        match self.mode {
            Mode::Solo(a) => format!("solo {}", a.name()),
            Mode::Crew => "crew of 3".to_string(),
        }
    }
}

const DIFFS: [Difficulty; 3] = [
    Difficulty::Rookie,
    Difficulty::Veteran,
    Difficulty::Gridbound,
];

fn all_groups() -> Vec<Group> {
    let mut v = vec![];
    for diff in DIFFS {
        for a in Archetype::ALL {
            v.push(Group {
                mode: Mode::Solo(a),
                diff,
            });
        }
        v.push(Group {
            mode: Mode::Crew,
            diff,
        });
    }
    v
}

fn make_game(group: &Group, seed: u64) -> Game {
    let heroes: Vec<Hero> = match group.mode {
        Mode::Solo(a) => {
            let mut rng = Rng::new(seed ^ 0xBA1A_5EED ^ ((a as u64) << 40));
            vec![Hero::roll(&mut rng, 1, "Solo".into(), a)]
        }
        Mode::Crew => {
            let mut rng = Rng::new(seed ^ 0xC4E3_77AA);
            (0..3)
                .map(|i| {
                    let a = Archetype::ALL[(seed as usize + i) % 6];
                    Hero::roll(&mut rng, i as u32 + 1, format!("Crew{i}"), a)
                })
                .collect()
        }
    };
    let rules = RuleOptions {
        difficulty: group.diff,
        ..Default::default()
    };
    Game::new(seed, heroes, rules)
}

// ---------------------------------------------------------------------------------------------
// Per-game result
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Default, Debug)]
struct RunResult {
    ended: bool,
    wiped: bool,
    stalled: bool,
    panicked: bool,
    note: String,
    depth: u32,
    bosses: u32,
    killer: Option<String>,
    earned: u32,
    spent_shop: u32,
    spent_other: u32,
    bought: [u32; 5], // heal, armor, weapon, shield, other
    heals_potion: u32,
    heals_brick: u32,
    avg_level: f64,
    steps: u32,
    fights: u32,
    fights_starved: u32,
    escapes: u32,
}

const BOUGHT_NAMES: [&str; 5] = ["heal", "armor", "weapon", "shield", "other"];

// ---------------------------------------------------------------------------------------------
// Helpers: dice, probabilities, expected damage
// ---------------------------------------------------------------------------------------------

fn avg(d: Dice) -> f64 {
    d.count as f64 * (d.sides as f64 + 1.0) / 2.0 + d.bonus as f64
}

/// Probability that d20 + modifier meets `dr` (nat 20 wins, nat 1 fails).
fn p_test(modifier: i32, dr: i32) -> f64 {
    let need = (dr - modifier).max(2);
    let n = (20 - need).max(0); // naturals need..=19
    ((n + 1) as f64 / 20.0).clamp(0.05, 0.95)
}

fn weapon_expected(h: &Hero, w: &Weapon, dr: i32, armor: Option<Dice>, fixed_armor: bool) -> f64 {
    let m = h.ability(w.attack_ability()) + w.hit_bonus as i32;
    let red = match armor {
        None => 0.0,
        Some(a) if fixed_armor => a.half() as f64,
        Some(a) => avg(a),
    };
    let dmg = (avg(w.damage) + h.damage_bonus() as f64 - red).max(1.0);
    p_test(m, dr) * dmg
}

fn heal_avg(i: &Item) -> Option<f64> {
    match &i.kind {
        ItemKind::Potion(Potion::Healing(d)) => Some(avg(*d)),
        _ => None,
    }
}

fn hero_heal_idx(h: &Hero) -> Option<usize> {
    h.pack
        .iter()
        .enumerate()
        .filter_map(|(i, it)| heal_avg(it).map(|a| (i, a)))
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(i, _)| i)
}

fn count_heal(h: &Hero) -> usize {
    h.pack.iter().filter(|i| heal_avg(i).is_some()).count()
}

fn party_hp(g: &Game) -> (i32, i32) {
    g.heroes
        .iter()
        .filter(|h| h.alive)
        .fold((0, 0), |a, h| (a.0 + h.hp, a.1 + h.max_hp))
}

fn party_frac(g: &Game) -> f64 {
    let (a, b) = party_hp(g);
    if b == 0 { 0.0 } else { a as f64 / b as f64 }
}

fn starved(g: &Game) -> bool {
    !g.heroes.iter().any(|h| h.alive && count_heal(h) > 0)
}

fn item_kind_bucket(i: &Item) -> usize {
    match &i.kind {
        k if heal_avg(i).is_some() && matches!(k, ItemKind::Potion(_)) => 0,
        ItemKind::Armor { .. } => 1,
        ItemKind::Weapon(_) => 2,
        ItemKind::ShieldCell { .. } => 3,
        _ => 4,
    }
}

fn risky_label(l: &str) -> bool {
    const BAD: [&str; 7] = [
        "Sign away",
        "Take a debt",
        "Surrender a memory",
        "Volunteer",
        "Smash",
        "Rob ",
        "Wrench",
    ];
    BAD.iter().any(|b| l.contains(b))
}

// ---------------------------------------------------------------------------------------------
// The bot
// ---------------------------------------------------------------------------------------------

struct Bot {
    cap: u32,
    scene_taken: HashSet<u16>,
    in_scene: bool,
    scene_opens: HashMap<(u32, Pos), u32>,
    searched: HashSet<(u32, Pos)>,
    avoid: HashSet<(u32, Pos)>,
    escapes_at: HashMap<(u32, Pos), u32>,
    boss_mark: Option<(u32, u32)>, // (depth, tiles_entered when boss fell)
    no_cast: bool,
    last_cast_turn: Option<(u32, usize)>,
    // runner state
    res: RunResult,
    last_phase: String,
    last_action: String,
}

fn phase_name(p: &Phase) -> &'static str {
    match p {
        Phase::Exploring => "Exploring",
        Phase::Scene(_) => "Scene",
        Phase::Combat(_) => "Combat",
        Phase::LevelUp(_) => "LevelUp",
        Phase::Shop(_) => "Shop",
        Phase::Victory => "Victory",
        Phase::GameOver => "GameOver",
        Phase::Ended(_) => "Ended",
    }
}

impl Bot {
    fn new(cap: u32) -> Self {
        Bot {
            cap,
            scene_taken: HashSet::new(),
            in_scene: false,
            scene_opens: HashMap::new(),
            searched: HashSet::new(),
            avoid: HashSet::new(),
            escapes_at: HashMap::new(),
            boss_mark: None,
            no_cast: false,
            last_cast_turn: None,
            res: RunResult::default(),
            last_phase: String::new(),
            last_action: String::new(),
        }
    }

    fn play(&mut self, g: &mut Game) {
        let mut prev_combat = false;
        let mut prev_scrip = g.scrip;
        let mut idle = 0u32;
        let mut fp = fingerprint(g);
        let mut prev_boss_count = 0usize;
        loop {
            if self.res.steps >= self.cap {
                self.res.stalled = true;
                self.res.note = format!("step cap in {}", phase_name(&g.phase));
                break;
            }
            // Wipe / end detection (first wipe counts as the death).
            if matches!(g.phase, Phase::Ended(_)) {
                self.res.ended = true;
                break;
            }
            if g.heroes.iter().all(|h| !h.alive) || matches!(g.phase, Phase::GameOver) {
                self.res.wiped = true;
                self.res.killer = Some(killer_of(g));
                break;
            }
            // Combat start bookkeeping.
            let in_combat = matches!(g.phase, Phase::Combat(_));
            if in_combat && !prev_combat {
                self.res.fights += 1;
                if starved(g) {
                    self.res.fights_starved += 1;
                }
                self.last_cast_turn = None;
            }
            prev_combat = in_combat;
            if let Phase::Scene(s) = &g.phase {
                if !self.in_scene {
                    self.in_scene = true;
                    self.scene_taken.clear();
                    *self
                        .scene_opens
                        .entry((g.dungeon.depth, s.pos))
                        .or_default() += 1;
                }
            } else {
                self.in_scene = false;
            }
            if g.stats.bosses.len() != prev_boss_count {
                prev_boss_count = g.stats.bosses.len();
                self.boss_mark = Some((g.dungeon.depth, g.stats.tiles_entered));
            }

            let Some(action) = self.decide(g) else {
                self.res.stalled = true;
                self.res.note = format!("no action in {}", phase_name(&g.phase));
                break;
            };
            self.last_phase = phase_name(&g.phase).to_string();
            self.last_action = format!("{action:?}");
            let pre_heal = total_heal(g);
            let pre_bricks = total_bricks(g);
            let shop_item = match (&g.phase, &action) {
                (Phase::Shop(s), Action::Buy { index, .. }) => s.stock.get(*index).cloned(),
                _ => None,
            };
            let in_shop = matches!(g.phase, Phase::Shop(_));
            let before_escape =
                matches!(&g.phase, Phase::Combat(c) if c.result == Some(CombatResult::Escaped));
            let combat_pos = match &g.phase {
                Phase::Combat(c) => Some(c.pos),
                _ => None,
            };
            g.apply(action.clone());
            g.drain_events();
            self.res.steps += 1;
            if before_escape && let Some(p) = combat_pos {
                self.res.escapes += 1;
                self.avoid.insert((g.dungeon.depth, p));
                *self.escapes_at.entry((g.dungeon.depth, p)).or_default() += 1;
            }
            // Scrip accounting.
            if g.scrip > prev_scrip {
                self.res.earned += g.scrip - prev_scrip;
            } else if g.scrip < prev_scrip {
                let d = prev_scrip - g.scrip;
                if in_shop && matches!(action, Action::Buy { .. }) {
                    self.res.spent_shop += d;
                    if let Some(it) = &shop_item {
                        self.res.bought[item_kind_bucket(it)] += 1;
                    }
                } else {
                    self.res.spent_other += d;
                }
            }
            prev_scrip = g.scrip;
            let post_heal = total_heal(g);
            if post_heal < pre_heal {
                self.res.heals_potion += (pre_heal - post_heal) as u32;
            }
            let post_bricks = total_bricks(g);
            if post_bricks < pre_bricks
                && matches!(
                    action,
                    Action::UseItem { .. } | Action::Combat(CombatAction::UseItem { .. })
                )
            {
                self.res.heals_brick += (pre_bricks - post_bricks) as u32;
            }
            // Progress guard.
            let nfp = fingerprint(g);
            if nfp == fp {
                idle += 1;
                self.no_cast = matches!(action, Action::Combat(CombatAction::Cast { .. }));
                if idle >= 40 {
                    self.res.stalled = true;
                    self.res.note = format!(
                        "idle x40 in {} after {}",
                        phase_name(&g.phase),
                        self.last_action
                    );
                    break;
                }
            } else {
                idle = 0;
                self.no_cast = false;
            }
            fp = nfp;
        }
        // Finalise.
        self.res.depth = g.dungeon.depth;
        self.res.bosses = g.stats.bosses.len() as u32;
        let n = g.heroes.len().max(1) as f64;
        self.res.avg_level = g.heroes.iter().map(|h| h.level as f64).sum::<f64>() / n;
    }

    fn decide(&mut self, g: &Game) -> Option<Action> {
        match &g.phase {
            Phase::Exploring => self.explore(g),
            Phase::Scene(_) => Some(self.scene(g)),
            Phase::Combat(_) => Some(self.combat(g)),
            Phase::Shop(_) => Some(self.shop(g)),
            Phase::LevelUp(_) | Phase::Victory => Some(Action::Continue),
            Phase::GameOver | Phase::Ended(_) => None,
        }
    }

    // ---- Exploring ------------------------------------------------------------------------

    fn explore(&mut self, g: &Game) -> Option<Action> {
        // 1. Healing.
        if let Some(a) = self.explore_heal(g) {
            return Some(a);
        }
        let depth = g.dungeon.depth;
        // 2. Floor loot.
        if g.floor.get(&g.pos).is_some_and(|f| !f.is_empty())
            && self.searched.insert((depth, g.pos))
        {
            return Some(Action::Search);
        }
        // 3. Interact if not yet opened here (peeked tiles, interrupted scenes).
        if g.interaction_here().is_some()
            && self.scene_opens.get(&(depth, g.pos)).copied().unwrap_or(0) == 0
        {
            self.scene_opens.insert((depth, g.pos), 1);
            return Some(Action::Interact);
        }
        // 4. Descend after the boss and a little more exploring.
        if g.dungeon.boss_defeated {
            let mark = self
                .boss_mark
                .filter(|m| m.0 == depth)
                .map(|m| m.1)
                .unwrap_or(0);
            if g.stats.tiles_entered >= mark + 12 {
                return Some(Action::Descend);
            }
        }
        // 5. Navigation.
        match self.nav(g) {
            Some(a) => Some(a),
            None if g.dungeon.boss_defeated => Some(Action::Descend),
            None => None,
        }
    }

    fn explore_heal(&self, g: &Game) -> Option<Action> {
        let needy = g
            .heroes
            .iter()
            .enumerate()
            .filter(|(_, h)| h.alive && h.hp * 2 < h.max_hp)
            .min_by(|a, b| {
                (a.1.hp as f64 / a.1.max_hp as f64)
                    .partial_cmp(&(b.1.hp as f64 / b.1.max_hp as f64))
                    .unwrap()
            })?;
        let (hi, h) = needy;
        if let Some(i) = hero_heal_idx(h) {
            return Some(Action::UseItem { hero: hi, item: i });
        }
        // Borrow a potion from a party-mate.
        for (oi, o) in g.heroes.iter().enumerate() {
            if oi != hi
                && o.alive
                && let Some(i) = hero_heal_idx(o)
                && h.has_room(Slot::Pack)
            {
                return Some(Action::Give {
                    hero: oi,
                    slot: InvSlot::Pack(i),
                    to: hi,
                });
            }
        }
        // Nutrient bricks (1 HP each): only when the party has spares.
        let bricks: usize = g
            .heroes
            .iter()
            .map(|h| {
                h.pack
                    .iter()
                    .filter(|i| i.kind == ItemKind::NutrientBrick)
                    .count()
            })
            .sum();
        if bricks >= 2
            && let Some(i) = h
                .pack
                .iter()
                .position(|i| i.kind == ItemKind::NutrientBrick)
        {
            return Some(Action::UseItem { hero: hi, item: i });
        }
        None
    }

    fn nav(&self, g: &Game) -> Option<Action> {
        let depth = g.dungeon.depth;
        let leader = &g.heroes[g.leader_index()];
        let hp_ok = leader.hp * 10 > leader.max_hp * 7;
        let p0 = self.bfs(g, depth, false);
        let p1 = self.bfs(g, depth, true);
        let key_method = |g: &Game| {
            if g.find_item(|i| i.kind == ItemKind::AccessChit).is_some() {
                Some(UnlockMethod::Chit)
            } else if g.find_item(|i| i.kind == ItemKind::OverrideKey).is_some() {
                Some(UnlockMethod::Override)
            } else if g.find_item(|i| i.kind == ItemKind::BypassRig).is_some() {
                Some(UnlockMethod::Bypass)
            } else {
                None
            }
        };
        let to_action = |c: &Cand, locked: bool, method: Option<UnlockMethod>| -> Action {
            if c.at == g.pos {
                if locked {
                    Action::Unlock(c.dir, method.unwrap_or(UnlockMethod::Force))
                } else {
                    Action::Move(c.dir)
                }
            } else {
                Action::Move(c.first.unwrap())
            }
        };
        if let Some(c) = &p0.unlocked {
            return Some(to_action(c, false, None));
        }
        if let Some(c) = &p0.locked {
            if let Some(m) = key_method(g) {
                return Some(to_action(c, true, Some(m)));
            }
            if hp_ok {
                return Some(to_action(c, true, None));
            }
        }
        if let Some(c) = &p1.unlocked {
            return Some(to_action(c, false, None));
        }
        if let Some(c) = p1.locked.as_ref().or(p0.locked.as_ref()) {
            return Some(to_action(c, true, key_method(g)));
        }
        None
    }

    fn bfs(&self, g: &Game, depth: u32, include_avoided: bool) -> BfsOut {
        let mut out = BfsOut::default();
        let mut seen: HashSet<Pos> = HashSet::new();
        let mut q: VecDeque<(Pos, Option<Dir>, u32)> = VecDeque::new();
        seen.insert(g.pos);
        q.push_back((g.pos, None, 0));
        let mut best_u = u32::MAX;
        let mut best_l = u32::MAX;
        while let Some((p, first, dist)) = q.pop_front() {
            let Some(tile) = g.dungeon.tile(p) else {
                continue;
            };
            for d in Dir::ALL {
                let nb = p.step(d);
                let skip_avoid = !include_avoided && self.avoid.contains(&(depth, nb));
                match tile.exit(d) {
                    Exit::Wall => {}
                    Exit::Open => {
                        if g.dungeon.tile(nb).is_some() && !skip_avoid && seen.insert(nb) {
                            q.push_back((nb, first.or(Some(d)), dist + 1));
                        }
                    }
                    Exit::Door { locked: false } => match g.dungeon.tile(nb) {
                        Some(t) if t.visited => {
                            if !skip_avoid && seen.insert(nb) {
                                q.push_back((nb, first.or(Some(d)), dist + 1));
                            }
                        }
                        _ => {
                            if !skip_avoid && dist < best_u {
                                best_u = dist;
                                out.unlocked = Some(Cand {
                                    at: p,
                                    dir: d,
                                    first,
                                });
                            }
                        }
                    },
                    Exit::Door { locked: true } => {
                        if dist < best_l {
                            best_l = dist;
                            out.locked = Some(Cand {
                                at: p,
                                dir: d,
                                first,
                            });
                        }
                    }
                }
            }
        }
        out
    }

    // ---- Scenes ---------------------------------------------------------------------------

    fn scene(&mut self, g: &Game) -> Action {
        let Phase::Scene(s) = &g.phase else {
            return Action::Choose(0);
        };
        let opens = self
            .scene_opens
            .get(&(g.dungeon.depth, s.pos))
            .copied()
            .unwrap_or(0);
        if opens > 6 || self.scene_taken.len() >= 12 {
            return Action::Choose(0);
        }
        let hp = party_frac(g);
        let choices: Vec<Choice> = g
            .scene_choices()
            .into_iter()
            .filter(|c| c.enabled && c.code != 0 && !self.scene_taken.contains(&c.code))
            .filter(|c| !risky_label(&c.label))
            .collect();
        let hostile = |c: &Choice| c.label.starts_with("Attack") || c.label.starts_with("Refuse");
        // Options whose hint announces a fight are only taken by a healthy, levelled party.
        let fightish = |c: &Choice| {
            let h = c.hint.to_lowercase();
            ["boss", "fight", "summon", "no retreat", "combat", "battle"]
                .iter()
                .any(|w| h.contains(w))
        };
        let lvl = g
            .heroes
            .iter()
            .filter(|h| h.alive)
            .map(|h| h.level)
            .max()
            .unwrap_or(1);
        let brave = hp >= 0.8 && lvl > g.dungeon.depth;
        let pick = choices
            .iter()
            .find(|c| !hostile(c) && !fightish(c))
            .or_else(|| {
                if hp >= 0.6 {
                    choices.iter().find(|c| !fightish(c))
                } else {
                    None
                }
            })
            .or_else(|| if brave { choices.first() } else { None });
        match pick {
            Some(c) => {
                self.scene_taken.insert(c.code);
                Action::Choose(c.code)
            }
            None => Action::Choose(0),
        }
    }

    // ---- Shop -----------------------------------------------------------------------------

    fn shop(&mut self, g: &Game) -> Action {
        let Phase::Shop(shop) = &g.phase else {
            return Action::Continue;
        };
        let scrip = g.scrip;
        let afford = |i: &Item| i.value <= scrip;
        let living: Vec<usize> = g.living_heroes();
        // 1. Healing potions, up to 3 per hero.
        for &hi in &living {
            let h = &g.heroes[hi];
            if count_heal(h) >= 3 || !h.has_room(Slot::Pack) {
                continue;
            }
            let best = shop
                .stock
                .iter()
                .enumerate()
                .filter(|(_, i)| heal_avg(i).is_some() && afford(i))
                .max_by(|a, b| {
                    let ra = heal_avg(a.1).unwrap() / a.1.value.max(1) as f64;
                    let rb = heal_avg(b.1).unwrap() / b.1.value.max(1) as f64;
                    ra.partial_cmp(&rb).unwrap()
                });
            if let Some((idx, _)) = best {
                return Action::Buy {
                    index: idx,
                    hero: hi,
                };
            }
        }
        // 2. Armor.
        for &hi in &living {
            let h = &g.heroes[hi];
            let cur = h.armor_dice().map(avg).unwrap_or(0.0);
            let best = shop
                .stock
                .iter()
                .enumerate()
                .filter_map(|(i, it)| match &it.kind {
                    ItemKind::Armor { reduction, .. } if afford(it) && avg(*reduction) > cur => {
                        Some((i, avg(*reduction)))
                    }
                    _ => None,
                })
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            if let Some((idx, _)) = best {
                return Action::Buy {
                    index: idx,
                    hero: hi,
                };
            }
        }
        // 3. Weapons.
        for &hi in &living {
            let h = &g.heroes[hi];
            let score = |w: &Weapon| weapon_expected(h, w, 12, None, g.rules.fixed_armor);
            let cur_best = (0..h.weapons.len())
                .filter_map(|i| h.weapon(i))
                .map(score)
                .fold(0.0f64, f64::max);
            let worst = (0..h.weapons.len())
                .filter_map(|i| h.weapon(i).map(|w| (i, score(w))))
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            let best = shop
                .stock
                .iter()
                .enumerate()
                .filter_map(|(i, it)| match &it.kind {
                    ItemKind::Weapon(w) if afford(it) && score(w) > cur_best + 0.4 => {
                        Some((i, score(w)))
                    }
                    _ => None,
                })
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            if let Some((idx, _)) = best {
                if h.has_room(Slot::Weapon) {
                    return Action::Buy {
                        index: idx,
                        hero: hi,
                    };
                }
                if let Some((wi, _)) = worst {
                    return Action::Drop {
                        hero: hi,
                        slot: InvSlot::Weapon(wi),
                    };
                }
            }
        }
        // 4. Shield cells.
        for &hi in &living {
            let h = &g.heroes[hi];
            if h.pack
                .iter()
                .any(|i| matches!(i.kind, ItemKind::ShieldCell { .. }))
                || !h.has_room(Slot::Pack)
            {
                continue;
            }
            let best = shop
                .stock
                .iter()
                .enumerate()
                .filter_map(|(i, it)| match &it.kind {
                    ItemKind::ShieldCell { capacity } if afford(it) => Some((i, *capacity)),
                    _ => None,
                })
                .max_by_key(|a| a.1);
            if let Some((idx, _)) = best {
                return Action::Buy {
                    index: idx,
                    hero: hi,
                };
            }
        }
        Action::Continue
    }

    // ---- Combat ---------------------------------------------------------------------------

    fn combat(&mut self, g: &Game) -> Action {
        let Phase::Combat(c) = &g.phase else {
            return Action::Combat(CombatAction::Continue);
        };
        if c.result.is_some() {
            return Action::Combat(CombatAction::Continue);
        }
        let Turn::Hero(h) = c.turn else {
            return Action::Combat(CombatAction::Continue);
        };
        let hero = &g.heroes[h];
        let hp_frac = hero.hp as f64 / hero.max_hp.max(1) as f64;
        // Luck armed protects the death roll.
        if hp_frac < 0.35 && hero.luck > 0 && !hero.luck_armed {
            return Action::Combat(CombatAction::ToggleLuck);
        }
        // Retreat when the whole party is near death (not from bosses).
        let fled = self
            .escapes_at
            .get(&(g.dungeon.depth, c.pos))
            .copied()
            .unwrap_or(0);
        if party_frac(g) < 0.25 && !c.has_boss() && fled < 2 {
            return Action::Combat(CombatAction::Escape);
        }
        // Heal self.
        if hp_frac < 0.35
            && let Some(i) = hero_heal_idx(hero)
        {
            return Action::Combat(CombatAction::UseItem { item: i });
        }
        // Target: lowest HP living enemy.
        let Some((target, enemy)) = c.living().min_by_key(|(i, e)| (e.hp, *i)) else {
            return Action::Combat(CombatAction::Continue);
        };
        // Best weapon by expected damage against that target.
        let (wi, _wexp) = (0..hero.weapons.len())
            .filter_map(|i| hero.weapon(i).map(|w| (i, w)))
            .map(|(i, w)| {
                (
                    i,
                    weapon_expected(hero, w, enemy.hit_dr(), enemy.armor, g.rules.fixed_armor),
                )
            })
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .unwrap_or((0, 0.0));
        // Chips (Sigils) when Focus is not negative.
        let turn_key = (c.round, h);
        let jammed_now = self.last_cast_turn == Some(turn_key) && self.no_cast;
        if hero.ability(Ability::Focus) >= 0 && !jammed_now && !hero.chips.is_empty() {
            let conduit = if hero.has_implant(gloam_core::items::Implant::ArcConduit) {
                2
            } else {
                0
            };
            let mut best: Option<(usize, f64, usize)> = None;
            for (ci, it) in hero.chips.iter().enumerate() {
                let ItemKind::Chip(ch) = &it.kind else {
                    continue;
                };
                let p = p_test(hero.ability(Ability::Focus), ch.dr() - conduit);
                if p < 0.5 {
                    continue;
                }
                let s = ch.sigil;
                let (score, tgt) = if let Some(d) = s.damage() {
                    (
                        p * avg(d) * if s == Sigil::SwarmScript { 2.0 } else { 1.0 },
                        target,
                    )
                } else if s == Sigil::ConjureConstruct && c.round == 1 && c.enemies.len() >= 2 {
                    (p * 4.0, target)
                } else if matches!(s, Sigil::PocketVoid) && !enemy.is_boss() && enemy.max_hp >= 8 {
                    (p * 6.0, target)
                } else if matches!(s, Sigil::DreadStatic) && !enemy.is_boss() && party_frac(g) < 0.5
                {
                    (p * 5.0, target)
                } else {
                    continue;
                };
                if best.is_none_or(|b| score > b.1) {
                    best = Some((ci, score, tgt));
                }
            }
            if let Some((ci, _, tgt)) = best {
                self.last_cast_turn = Some(turn_key);
                return Action::Combat(CombatAction::Cast {
                    chip: ci,
                    target: tgt,
                });
            }
        }
        Action::Combat(CombatAction::Attack {
            weapon: wi,
            target,
            mighty: false,
        })
    }
}

#[derive(Default)]
struct BfsOut {
    unlocked: Option<Cand>,
    locked: Option<Cand>,
}
struct Cand {
    at: Pos,
    dir: Dir,
    first: Option<Dir>,
}

fn total_heal(g: &Game) -> usize {
    g.heroes.iter().filter(|h| h.alive).map(count_heal).sum()
}
fn total_bricks(g: &Game) -> usize {
    g.heroes
        .iter()
        .filter(|h| h.alive)
        .map(|h| {
            h.pack
                .iter()
                .filter(|i| i.kind == ItemKind::NutrientBrick)
                .count()
        })
        .sum()
}

type Fp = (Rng, &'static str, Pos, u32, i32, usize, u32);

fn fingerprint(g: &Game) -> Fp {
    (
        g.rng.clone(),
        phase_name(&g.phase),
        g.pos,
        g.scrip,
        g.heroes.iter().map(|h| h.hp).sum(),
        g.heroes.iter().map(|h| h.item_count()).sum::<usize>()
            + g.floor.values().map(|v| v.len()).sum::<usize>(),
        g.dungeon.depth * 1000 + g.dungeon.tiles.len() as u32,
    )
}

/// Attribute the killing blow (see module docs).
fn killer_of(g: &Game) -> String {
    let lines = &g.log;
    let last_dead = lines.iter().rposition(|l| l.text.ends_with("is dead."));
    if let Some(end) = last_dead {
        let start = end.saturating_sub(12);
        for l in lines[start..=end].iter().rev() {
            if l.tone == Tone::Bad
                && let Some(i) = l.text.find("'s ")
                && l.text.contains(" hits ")
            {
                return l.text[..i].to_string();
            }
        }
    }
    if let Phase::Combat(c) = &g.phase
        && let Some((_, e)) = c.living().next()
    {
        return format!("(effect) fighting {}", e.name);
    }
    "(effect)".to_string()
}

fn run_one(group: Group, seed: u64, cap: u32) -> RunResult {
    let mut g = make_game(&group, seed);
    let mut bot = Bot::new(cap);
    let r = std::panic::catch_unwind(AssertUnwindSafe(|| bot.play(&mut g)));
    if let Err(e) = r {
        let msg = e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        bot.res.panicked = true;
        bot.res.note = format!(
            "PANIC in {} after {}: {msg}",
            bot.last_phase, bot.last_action
        );
        bot.res.depth = g.dungeon.depth;
    }
    bot.res
}

// ---------------------------------------------------------------------------------------------
// Aggregation
// ---------------------------------------------------------------------------------------------

#[derive(Default, Clone)]
struct Agg {
    runs: u32,
    ended: u32,
    wiped: u32,
    stalled: u32,
    panicked: u32,
    depths: Vec<u32>,
    bosses: u32,
    death_depth: [u32; 5],
    killers: BTreeMap<String, u32>,
    earned: u64,
    spent_shop: u64,
    spent_other: u64,
    bought: [u64; 5],
    heals_potion: u64,
    heals_brick: u64,
    level: f64,
    steps: u64,
    fights: u64,
    starved: u64,
    escapes: u64,
}

impl Agg {
    fn add(&mut self, r: &RunResult) {
        self.runs += 1;
        self.ended += r.ended as u32;
        self.wiped += r.wiped as u32;
        self.stalled += r.stalled as u32;
        self.panicked += r.panicked as u32;
        self.depths.push(r.depth);
        self.bosses += r.bosses;
        if r.wiped {
            self.death_depth[(r.depth.clamp(1, 5) - 1) as usize] += 1;
            if let Some(k) = &r.killer {
                *self.killers.entry(k.clone()).or_default() += 1;
            }
        }
        self.earned += r.earned as u64;
        self.spent_shop += r.spent_shop as u64;
        self.spent_other += r.spent_other as u64;
        for i in 0..5 {
            self.bought[i] += r.bought[i] as u64;
        }
        self.heals_potion += r.heals_potion as u64;
        self.heals_brick += r.heals_brick as u64;
        self.level += r.avg_level;
        self.steps += r.steps as u64;
        self.fights += r.fights as u64;
        self.starved += r.fights_starved as u64;
        self.escapes += r.escapes as u64;
    }
    fn n(&self) -> f64 {
        self.runs.max(1) as f64
    }
    fn pct(&self, x: u32) -> f64 {
        100.0 * x as f64 / self.n()
    }
    fn win(&self) -> f64 {
        self.pct(self.ended)
    }
    fn mean_depth(&self) -> f64 {
        self.depths.iter().sum::<u32>() as f64 / self.n()
    }
    fn median_depth(&self) -> f64 {
        let mut d = self.depths.clone();
        d.sort();
        if d.is_empty() {
            return 0.0;
        }
        let m = d.len() / 2;
        if d.len() % 2 == 1 {
            d[m] as f64
        } else {
            (d[m - 1] + d[m]) as f64 / 2.0
        }
    }
    fn starve_pct(&self) -> f64 {
        if self.fights == 0 {
            0.0
        } else {
            100.0 * self.starved as f64 / self.fights as f64
        }
    }
    fn top_killers(&self, k: usize) -> Vec<(String, u32)> {
        let mut v: Vec<_> = self.killers.iter().map(|(a, b)| (a.clone(), *b)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(k);
        v
    }
    fn merge(&mut self, o: &Agg) {
        self.runs += o.runs;
        self.ended += o.ended;
        self.wiped += o.wiped;
        self.stalled += o.stalled;
        self.panicked += o.panicked;
        self.depths.extend(&o.depths);
        self.bosses += o.bosses;
        for i in 0..5 {
            self.death_depth[i] += o.death_depth[i];
            self.bought[i] += o.bought[i];
        }
        for (k, v) in &o.killers {
            *self.killers.entry(k.clone()).or_default() += v;
        }
        self.earned += o.earned;
        self.spent_shop += o.spent_shop;
        self.spent_other += o.spent_other;
        self.heals_potion += o.heals_potion;
        self.heals_brick += o.heals_brick;
        self.level += o.level;
        self.steps += o.steps;
        self.fights += o.fights;
        self.starved += o.starved;
        self.escapes += o.escapes;
    }
    fn json(&self) -> serde_json::Value {
        let bought: serde_json::Map<String, serde_json::Value> = BOUGHT_NAMES
            .iter()
            .enumerate()
            .map(|(i, n)| {
                (
                    n.to_string(),
                    serde_json::json!(self.bought[i] as f64 / self.n()),
                )
            })
            .collect();
        serde_json::json!({
            "runs": self.runs,
            "finished_pct": self.win(),
            "wiped_pct": self.pct(self.wiped),
            "stalled_pct": self.pct(self.stalled),
            "panics": self.panicked,
            "mean_depth": self.mean_depth(),
            "median_depth": self.median_depth(),
            "mean_bosses": self.bosses as f64 / self.n(),
            "deaths_by_depth": self.death_depth,
            "top_killers": self.top_killers(5).into_iter().map(|(k, v)| serde_json::json!({"name": k, "count": v})).collect::<Vec<_>>(),
            "mean_scrip_earned": self.earned as f64 / self.n(),
            "mean_scrip_spent_shop": self.spent_shop as f64 / self.n(),
            "mean_scrip_spent_other": self.spent_other as f64 / self.n(),
            "mean_items_bought": bought,
            "mean_heal_potions_used": self.heals_potion as f64 / self.n(),
            "mean_bricks_eaten": self.heals_brick as f64 / self.n(),
            "mean_hero_level": self.level / self.n(),
            "mean_actions": self.steps as f64 / self.n(),
            "fights_per_game": self.fights as f64 / self.n(),
            "escapes_per_game": self.escapes as f64 / self.n(),
            "starved_fight_pct": self.starve_pct(),
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut seeds = 40u64;
    let mut base = 0u64;
    let mut cap = 6000u32;
    let mut json = false;
    let mut threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let mut i = 0;
    while i < args.len() {
        let next = |i: usize| args.get(i + 1).and_then(|s| s.parse::<u64>().ok());
        match args[i].as_str() {
            "--seeds" => {
                seeds = next(i).unwrap_or(seeds);
                i += 1;
            }
            "--base" => {
                base = next(i).unwrap_or(base);
                i += 1;
            }
            "--cap" => {
                cap = next(i).unwrap_or(cap as u64) as u32;
                i += 1;
            }
            "--threads" => {
                threads = next(i).unwrap_or(threads as u64).max(1) as usize;
                i += 1;
            }
            "--json" => json = true,
            "--trace" => {
                // --trace <group index> <seed>: play one game, print the tail of its log.
                let gi = next(i).unwrap_or(0) as usize;
                let seed = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(0);
                let groups = all_groups();
                let mut g = make_game(&groups[gi], seed);
                let mut bot = Bot::new(cap);
                bot.play(&mut g);
                for l in g.log.iter().rev().take(80).rev() {
                    println!("{}", l.text);
                }
                println!(
                    "-- {:?} stalled={} note={}",
                    phase_name(&g.phase),
                    bot.res.stalled,
                    bot.res.note
                );
                return;
            }
            other => {
                eprintln!(
                    "unknown argument {other}\nusage: balance [--seeds N] [--base N] [--cap N] [--threads N] [--json]"
                );
                std::process::exit(2);
            }
        }
        i += 1;
    }

    std::panic::set_hook(Box::new(|_| {})); // panics are caught and reported per run
    let groups = all_groups();
    let jobs: Vec<(usize, u64)> = (0..groups.len())
        .flat_map(|gi| (0..seeds).map(move |s| (gi, base + s)))
        .collect();
    let results: Mutex<Vec<Option<RunResult>>> = Mutex::new(vec![None; jobs.len()]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                loop {
                    let j = next.fetch_add(1, Ordering::SeqCst);
                    if j >= jobs.len() {
                        break;
                    }
                    let (gi, seed) = jobs[j];
                    let r = run_one(groups[gi], seed, cap);
                    results.lock().unwrap()[j] = Some(r);
                }
            });
        }
    });
    let results: Vec<RunResult> = results
        .into_inner()
        .unwrap()
        .into_iter()
        .map(|r| r.unwrap())
        .collect();

    let mut aggs: Vec<Agg> = vec![Agg::default(); groups.len()];
    let mut problems: Vec<String> = vec![];
    // Crew-presence: every crew game counts once for each of its three archetypes.
    let mut presence: Vec<Vec<Agg>> = vec![vec![Agg::default(); 6]; DIFFS.len()];
    for (j, r) in results.iter().enumerate() {
        let (gi, seed) = jobs[j];
        aggs[gi].add(r);
        if groups[gi].mode == Mode::Crew {
            let di = DIFFS
                .iter()
                .position(|d| d.name() == groups[gi].diff.name())
                .unwrap();
            for m in 0..3 {
                presence[di][(seed as usize + m) % 6].add(r);
            }
        }
        if r.panicked || r.stalled {
            problems.push(format!(
                "{} / {} seed {seed}: {}{}",
                groups[gi].label(),
                groups[gi].diff.name(),
                if r.panicked { "" } else { "STALL " },
                r.note
            ));
        }
    }

    if json {
        let groups_json: Vec<_> = groups
            .iter()
            .zip(&aggs)
            .map(|(g, a)| {
                let mut v = a.json();
                v["group"] = serde_json::json!(g.label());
                v["difficulty"] = serde_json::json!(g.diff.name());
                v
            })
            .collect();
        let out = serde_json::json!({
            "seeds": seeds, "base": base, "cap": cap,
            "groups": groups_json,
            "crew_presence": DIFFS.iter().enumerate().map(|(di, d)| serde_json::json!({
                "difficulty": d.name(),
                "archetypes": Archetype::ALL.iter().enumerate().map(|(ai, a)| {
                    let p = &presence[di][ai];
                    serde_json::json!({"archetype": a.name(), "games": p.runs, "finished_pct": p.win(), "mean_depth": p.mean_depth()})
                }).collect::<Vec<_>>()
            })).collect::<Vec<_>>(),
            "problems": problems,
        });
        println!("{}", serde_json::to_string_pretty(&out).unwrap());
        return;
    }
    print_report(&groups, &aggs, &presence, &problems, seeds, cap);
}

fn print_report(
    groups: &[Group],
    aggs: &[Agg],
    presence: &[Vec<Agg>],
    problems: &[String],
    seeds: u64,
    cap: u32,
) {
    println!(
        "Gloamgrid balance report: {seeds} seeds per group, action cap {cap}, rules default (crits on)."
    );
    println!(
        "Bot: heuristic (heal <50% explore / <35% combat, lowest-HP target, best weapon, chips when FOC>=0, escape <25% party HP)."
    );
    for diff in DIFFS {
        println!("\n=== {} ===", diff.name());
        println!(
            "{:<18}{:>5}{:>7}{:>7}{:>7}{:>6}{:>6}{:>6}{:>6}{:>7}{:>7}{:>6}{:>7}{:>7}",
            "group",
            "runs",
            "win%",
            "wipe%",
            "stall%",
            "dMean",
            "dMed",
            "boss",
            "lvl",
            "earn",
            "spent",
            "heal",
            "starv%",
            "acts"
        );
        for (g, a) in groups
            .iter()
            .zip(aggs)
            .filter(|(g, _)| g.diff.name() == diff.name())
        {
            println!(
                "{:<18}{:>5}{:>7.1}{:>7.1}{:>7.1}{:>6.2}{:>6.1}{:>6.2}{:>6.2}{:>7.0}{:>7.0}{:>6.1}{:>7.1}{:>7.0}",
                g.label(),
                a.runs,
                a.win(),
                a.pct(a.wiped),
                a.pct(a.stalled),
                a.mean_depth(),
                a.median_depth(),
                a.bosses as f64 / a.n(),
                a.level / a.n(),
                a.earned as f64 / a.n(),
                (a.spent_shop + a.spent_other) as f64 / a.n(),
                a.heals_potion as f64 / a.n(),
                a.starve_pct(),
                a.steps as f64 / a.n(),
            );
        }
        println!(
            "\nDeaths by depth (1..5) | items bought per game (heal/armor/weapon/shield/other) | top killers"
        );
        for (g, a) in groups
            .iter()
            .zip(aggs)
            .filter(|(g, _)| g.diff.name() == diff.name())
        {
            let killers = a
                .top_killers(2)
                .into_iter()
                .map(|(k, v)| format!("{k} x{v}"))
                .collect::<Vec<_>>()
                .join(", ");
            println!(
                "{:<18} {:>3} {:>3} {:>3} {:>3} {:>3} | {:>4.1} {:>4.1} {:>4.1} {:>4.1} {:>4.1} | {}",
                g.label(),
                a.death_depth[0],
                a.death_depth[1],
                a.death_depth[2],
                a.death_depth[3],
                a.death_depth[4],
                a.bought[0] as f64 / a.n(),
                a.bought[1] as f64 / a.n(),
                a.bought[2] as f64 / a.n(),
                a.bought[3] as f64 / a.n(),
                a.bought[4] as f64 / a.n(),
                if killers.is_empty() {
                    "-".into()
                } else {
                    killers
                }
            );
        }
    }

    // Archetype ordering vs the solo baseline.
    println!(
        "\n=== Archetype ordering vs solo baseline (win% delta vs mean of the 6 solo archetypes) ==="
    );
    let mut pooled: Vec<(String, Agg)> = vec![];
    for diff in DIFFS {
        let rows: Vec<(String, &Agg)> = groups
            .iter()
            .zip(aggs)
            .filter(|(g, _)| g.diff.name() == diff.name())
            .map(|(g, a)| (g.label(), a))
            .collect();
        let solo: Vec<&(String, &Agg)> = rows.iter().filter(|r| r.0.starts_with("solo")).collect();
        let base_win = solo.iter().map(|r| r.1.win()).sum::<f64>() / solo.len().max(1) as f64;
        let base_depth =
            solo.iter().map(|r| r.1.mean_depth()).sum::<f64>() / solo.len().max(1) as f64;
        let mut sorted: Vec<&(String, &Agg)> = rows.iter().collect();
        sorted.sort_by(|a, b| {
            b.1.win()
                .partial_cmp(&a.1.win())
                .unwrap()
                .then(b.1.mean_depth().partial_cmp(&a.1.mean_depth()).unwrap())
        });
        println!(
            "{} (solo baseline: win {:.1}%, depth {:.2})",
            diff.name(),
            base_win,
            base_depth
        );
        for r in sorted {
            println!(
                "   {:<18} win {:>5.1}% ({:+5.1})  depth {:.2} ({:+.2})",
                r.0,
                r.1.win(),
                r.1.win() - base_win,
                r.1.mean_depth(),
                r.1.mean_depth() - base_depth
            );
        }
        for (l, a) in rows {
            match pooled.iter_mut().find(|p| p.0 == l) {
                Some(p) => p.1.merge(a),
                None => pooled.push((l, a.clone())),
            }
        }
    }
    println!("Pooled over all three difficulties");
    let mut sorted: Vec<&(String, Agg)> = pooled.iter().collect();
    sorted.sort_by(|a, b| {
        b.1.win()
            .partial_cmp(&a.1.win())
            .unwrap()
            .then(b.1.mean_depth().partial_cmp(&a.1.mean_depth()).unwrap())
    });
    for r in sorted {
        println!(
            "   {:<18} win {:>5.1}%  depth {:.2}  starved fights {:>4.1}%",
            r.0,
            r.1.win(),
            r.1.mean_depth(),
            r.1.starve_pct()
        );
    }

    println!(
        "\n=== Crew-presence ordering (crew games containing the archetype; confounded by teammates) ==="
    );
    for (di, diff) in DIFFS.iter().enumerate() {
        let mut v: Vec<(&str, &Agg)> = Archetype::ALL
            .iter()
            .enumerate()
            .map(|(ai, a)| (a.name(), &presence[di][ai]))
            .collect();
        v.sort_by(|a, b| {
            b.1.win()
                .partial_cmp(&a.1.win())
                .unwrap()
                .then(b.1.mean_depth().partial_cmp(&a.1.mean_depth()).unwrap())
        });
        let line = v
            .iter()
            .map(|(n, a)| format!("{n} {:.0}%/d{:.2}", a.win(), a.mean_depth()))
            .collect::<Vec<_>>()
            .join("  >  ");
        println!("{:<10} {line}", diff.name());
    }

    println!("\n=== Problems (panics and stalls) ===");
    if problems.is_empty() {
        println!("none");
    }
    for p in problems.iter().take(40) {
        println!("{p}");
    }
    if problems.len() > 40 {
        println!("... and {} more", problems.len() - 40);
    }
}
