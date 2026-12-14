//! The authoritative game state and its action dispatcher.
//!
//! Front-ends read the state and submit [`Action`]s; every rule is resolved here, producing log
//! lines and [`Event`]s for presentation. The whole struct is serialisable for saves.

use crate::combat::{Combat, CombatAction};
use crate::dungeon::{Dir, Dungeon, ENTRANCE, Pos};
use crate::hero::{Companion, Condition, Hero};
use crate::items::{Item, ItemKind, Slot};
use crate::rng::{Dice, Rng};
use crate::stats::{ABILITY_MAX, Ability, TestResult, roll_test};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SAVE_VERSION: u32 = 1;
/// Sector depth of the Heartwell: beating its boss ends the expedition.
pub const FINAL_DEPTH: u32 = 5;
const LOG_CAP: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Rookie,
    Veteran,
    Gridbound,
}

impl Difficulty {
    pub fn enemy_hp_bonus(self) -> i32 {
        match self {
            Difficulty::Rookie => -1,
            Difficulty::Veteran => 0,
            Difficulty::Gridbound => 2,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Rookie => "Rookie",
            Difficulty::Veteran => "Veteran",
            Difficulty::Gridbound => "Gridbound",
        }
    }
}

/// Optional rules. Chosen at new game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleOptions {
    /// Faster combat: armor subtracts half its die instead of a roll.
    pub fixed_armor: bool,
    /// Damage dice explode on their maximum.
    pub exploding_dice: bool,
    /// Natural 20 on an attack doubles damage.
    pub critical_hits: bool,
    pub difficulty: Difficulty,
}

impl Default for RuleOptions {
    fn default() -> Self {
        RuleOptions {
            fixed_armor: false,
            exploding_dice: false,
            critical_hits: true,
            difficulty: Difficulty::Veteran,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    Info,
    Roll,
    Good,
    Bad,
    Danger,
    Loot,
    Story,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogLine {
    pub tone: Tone,
    pub text: String,
}

/// Presentation cues emitted by rules resolution, drained by the front-end each frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    CombatStart,
    Victory,
    Defeat,
    Miss { enemy: u32 },
    EnemyHurt { enemy: u32, amount: i32 },
    EnemyDied { enemy: u32 },
    HeroHurt { hero: usize, amount: i32 },
    HeroDodged { hero: usize },
    HeroHealed { hero: usize, amount: i32 },
    HeroDied { hero: usize },
    Test { success: bool },
    Sigil,
    Drink,
    DoorOpened,
    DoorLocked,
    Unlocked,
    Trap,
    Loot,
    LevelUp,
    Step,
    BossReveal,
    Ending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SceneKind {
    Site(u8),
    Contact(u8),
    Treasure,
    /// Items lying on the floor (dropped gear, fallen comrades).
    Loot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub kind: SceneKind,
    pub pos: Pos,
    /// Outcome lines shown under the scene description since it opened.
    pub notes: Vec<String>,
}

/// A button offered in a scene. `code` 0 always means "leave".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub code: u16,
    pub label: String,
    pub hint: String,
    pub enabled: bool,
}

impl Choice {
    pub fn new(code: u16, label: impl Into<String>, hint: impl Into<String>) -> Self {
        Choice {
            code,
            label: label.into(),
            hint: hint.into(),
            enabled: true,
        }
    }
    pub fn enabled(mut self, on: bool) -> Self {
        self.enabled = on;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShopKind {
    /// The level-up shop: the whole shop catalogue, pays full price.
    Outfitter,
    /// A trading contact.
    Contact(u8),
    /// A trading site.
    Site(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shop {
    pub kind: ShopKind,
    pub stock: Vec<Item>,
    /// Percentage of item value paid when the party sells.
    pub buy_rate: u32,
    /// Whether the shop buys at all.
    pub buys: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelUpReport {
    pub lines: Vec<String>,
    pub then_shop: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    /// The Hush Incarnate falls and the Tap is severed from the Gloam.
    Severed,
    /// The Warden-General falls and the Concord's Tap is yours.
    Claimed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Exploring,
    Scene(Scene),
    Combat(Combat),
    LevelUp(LevelUpReport),
    Shop(Shop),
    /// The sector's boss has fallen.
    Victory,
    /// Every hero is dead. A new Delver may enter the same sector.
    GameOver,
    Ended(Ending),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvSlot {
    Weapon(usize),
    Chip(usize),
    Implant(usize),
    Pack(usize),
    Armor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnlockMethod {
    Chit,
    Override,
    Bypass,
    /// Force the door with Brawn (prevents soft-locks).
    Force,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PeekMethod {
    Lens,
    Probe,
    Scout,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Move(Dir),
    Unlock(Dir, UnlockMethod),
    Peek(Dir, PeekMethod),
    BreakWall(Dir),
    UseItem {
        hero: usize,
        item: usize,
    },
    CastLight {
        hero: usize,
        chip: usize,
    },
    Drop {
        hero: usize,
        slot: InvSlot,
    },
    Give {
        hero: usize,
        slot: InvSlot,
        to: usize,
    },
    SelectLeader(usize),
    Choose(u16),
    Combat(CombatAction),
    Buy {
        index: usize,
        hero: usize,
    },
    Sell {
        hero: usize,
        slot: InvSlot,
    },
    Continue,
    Descend,
    Recruit(Box<Hero>),
    /// Re-open the current tile's NPC / structure / treasure interaction.
    Interact,
    /// Look at items lying on the floor.
    Search,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Flags {
    /// An echo from the lattice will interfere in the next fight.
    pub echo_pending: bool,
    /// Chambers left to drift through unnoticed.
    pub cloak_tiles: u8,
    /// The client died while under protection.
    pub client_lost: bool,
    /// Lantern Ward: the next non-boss monsters behind a door can be avoided.
    pub lumen_ward: bool,
    /// Global story facts set by scenarios (persist for the whole run).
    pub facts: BTreeSet<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trophy {
    /// Salvage from a slain monster (cores, traces, samples).
    Monster(u8),
    /// Token from a slain contact.
    Contact(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RunStats {
    pub kills: u32,
    /// Kills per monster kind.
    pub kill_counts: BTreeMap<u8, u32>,
    /// Experience toward the next party level.
    pub xp: u32,
    /// Number of party level-ups earned from experience.
    pub rank: u32,
    /// Monster kinds ever encountered.
    pub seen: BTreeSet<u8>,
    pub bosses: Vec<u8>,
    pub tiles_entered: u32,
    pub scrip_earned: u32,
    pub heroes_lost: u32,
    pub delves_completed: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub version: u32,
    pub seed: u64,
    pub rng: Rng,
    pub rules: RuleOptions,
    pub heroes: Vec<Hero>,
    pub companions: Vec<Companion>,
    pub scrip: u32,
    pub dungeon: Dungeon,
    pub pos: Pos,
    /// The tile the party came from (escape target).
    pub prev_pos: Pos,
    pub leader: usize,
    pub phase: Phase,
    pub log: Vec<LogLine>,
    pub flags: Flags,
    pub trophies: Vec<Trophy>,
    pub stats: RunStats,
    /// Items on the floor per tile (dropped, or left by the fallen).
    pub floor: BTreeMap<Pos, Vec<Item>>,
    pub uid_counter: u32,
    /// Go to the Victory/ending screen after the level-up shop closes.
    pub pending_victory: bool,
    /// The ending to show after the final boss falls.
    pub pending_ending: Option<Ending>,
    pub next_hero_id: u32,
    #[serde(skip)]
    pub events: Vec<Event>,
}

impl Game {
    pub fn new(seed: u64, mut heroes: Vec<Hero>, rules: RuleOptions) -> Self {
        // Smaller crews are sturdier and luckier (v1.1 balance): the game is tuned for three.
        let (bonus_hp, bonus_luck) = match heroes.len() {
            1 => (6, 2),
            2 => (3, 1),
            _ => (0, 0),
        };
        for h in &mut heroes {
            h.max_hp += bonus_hp;
            h.hp += bonus_hp;
            h.luck = h.luck.saturating_add(bonus_luck);
        }
        let mut rng = Rng::new(seed);
        let dungeon = Dungeon::new(1, &mut rng);
        let next_hero_id = heroes.iter().map(|h| h.id).max().unwrap_or(0) + 1;
        let mut g = Game {
            version: SAVE_VERSION,
            seed,
            rng,
            rules,
            heroes,
            companions: vec![],
            scrip: 0,
            dungeon,
            pos: ENTRANCE,
            prev_pos: ENTRANCE,
            leader: 0,
            phase: Phase::Exploring,
            log: vec![],
            flags: Flags::default(),
            trophies: vec![],
            stats: RunStats::default(),
            floor: BTreeMap::new(),
            uid_counter: 0,
            pending_victory: false,
            pending_ending: None,
            next_hero_id,
            events: vec![],
        };
        g.log(Tone::Story, "The Concord lift drops you at the Sump Terraces. Somewhere below, the Gloam hums a note you can feel in your teeth.".into());
        g.log(
            Tone::Info,
            "Choose a door. Locked doors need an access chit, a bypass rig — or brute force."
                .into(),
        );
        g
    }

    // ---- Logging ----------------------------------------------------------------------------

    pub fn log(&mut self, tone: Tone, text: String) {
        if let Phase::Scene(s) = &mut self.phase
            && tone != Tone::Roll
        {
            s.notes.push(text.clone());
        }
        self.log.push(LogLine { tone, text });
        if self.log.len() > LOG_CAP {
            let excess = self.log.len() - LOG_CAP;
            self.log.drain(..excess);
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    // ---- Tests, damage and death -----------------------------------------------------------

    pub fn test(&mut self, h: usize, ability: Ability, dr: i32, what: &str) -> TestResult {
        self.test_mod(h, ability, 0, dr, what)
    }

    /// d20 + ability (+ situational modifier) vs DR. An armed Luck point rerolls a failure.
    pub fn test_mod(
        &mut self,
        h: usize,
        ability: Ability,
        modifier: i32,
        dr: i32,
        what: &str,
    ) -> TestResult {
        let m = self.heroes[h].ability(ability) + modifier;
        let mut r = roll_test(&mut self.rng, Some(ability), m, dr);
        if !r.success && self.heroes[h].luck_armed && self.heroes[h].luck > 0 {
            self.heroes[h].luck -= 1;
            self.heroes[h].luck_armed = false;
            let first = r.describe();
            r = roll_test(&mut self.rng, Some(ability), m, dr);
            r.lucky_reroll = true;
            self.log(
                Tone::Roll,
                format!("{} — {what}: {first}", self.heroes[h].name),
            );
        }
        self.log(
            Tone::Roll,
            format!("{} — {what}: {}", self.heroes[h].name, r.describe()),
        );
        self.events.push(Event::Test { success: r.success });
        r
    }

    /// Damage a hero (armor already applied). Handles the death roll, coils and the fallen.
    pub fn hurt_hero(&mut self, h: usize, amount: i32, source: &str) {
        if !self.heroes[h].alive || amount <= 0 {
            return;
        }
        let mut amount = amount;
        if self.heroes[h].shield > 0 {
            let soaked = self.heroes[h].shield.min(amount);
            self.heroes[h].shield -= soaked;
            amount -= soaked;
            self.log(
                Tone::Good,
                format!("{}'s shield soaks {soaked} damage.", self.heroes[h].name),
            );
            if amount == 0 {
                self.events.push(Event::HeroDodged { hero: h });
                return;
            }
        }
        self.heroes[h].hp -= amount;
        self.events.push(Event::HeroHurt { hero: h, amount });
        if !matches!(self.phase, Phase::Combat(_)) {
            self.log(
                Tone::Bad,
                format!(
                    "{} takes {amount} damage from {source}.",
                    self.heroes[h].name
                ),
            );
        }
        if self.heroes[h].hp > 0 {
            return;
        }
        self.heroes[h].hp = 0;
        // Death roll: d6 1–3 dies, 4–6 survives with 1 HP.
        let mut roll = self.rng.die(6);
        let name = self.heroes[h].name.clone();
        if roll <= 3 && self.heroes[h].luck_armed && self.heroes[h].luck > 0 {
            self.heroes[h].luck -= 1;
            self.heroes[h].luck_armed = false;
            self.log(
                Tone::Roll,
                format!("{name} — death roll d6: {roll}. Luck reroll!"),
            );
            roll = self.rng.die(6);
        }
        self.log(
            Tone::Roll,
            format!(
                "{name} — death roll d6: {roll} ({})",
                if roll >= 4 { "survives" } else { "dies" }
            ),
        );
        if roll >= 4 {
            self.heroes[h].hp = 1;
            self.log(Tone::Good, format!("{name} clings to life with 1 HP!"));
            return;
        }
        if self.heroes[h]
            .take_pack(|k| matches!(k, ItemKind::SecondBreathCoil))
            .is_some()
        {
            self.heroes[h].hp = 1;
            self.log(
                Tone::Good,
                format!("{name}'s second-breath coil flares — they return from death with 1 HP!"),
            );
            return;
        }
        self.kill_hero(h);
    }

    fn kill_hero(&mut self, h: usize) {
        let name = self.heroes[h].name.clone();
        self.heroes[h].alive = false;
        self.heroes[h].conditions.clear();
        self.stats.heroes_lost += 1;
        self.events.push(Event::HeroDied { hero: h });
        self.log(Tone::Danger, format!("{name} is dead."));
        // Their gear stays on the floor for others to recover.
        let hero = &mut self.heroes[h];
        let mut items: Vec<Item> = vec![];
        items.append(&mut hero.weapons);
        items.append(&mut hero.chips);
        items.append(&mut hero.implants);
        items.append(&mut hero.pack);
        items.extend(hero.armor.take());
        if !items.is_empty() {
            self.floor.entry(self.pos).or_default().extend(items);
        }
        if !self.heroes[self.leader].alive
            && let Some(l) = self.living_heroes().first()
        {
            self.leader = *l;
        }
    }

    /// Read a chip: FOC vs its DR. Success counts a use; failure burns the reader and destroys it.
    pub fn run_chip(&mut self, h: usize, idx: usize) -> bool {
        let Some(Item {
            kind: ItemKind::Chip(s),
            ..
        }) = self.heroes[h].chips.get(idx).cloned()
        else {
            return false;
        };
        let conduit = if self.heroes[h].has_implant(crate::items::Implant::ArcConduit) {
            2
        } else {
            0
        };
        let t = self.test(
            h,
            Ability::Focus,
            s.dr() - conduit,
            &format!("run {}", s.sigil.name()),
        );
        if t.success {
            if let Some(Item {
                kind: ItemKind::Chip(s),
                ..
            }) = self.heroes[h].chips.get_mut(idx)
            {
                s.uses += 1;
            }
            true
        } else {
            let dmg = self.rng.roll_total(s.backlash());
            self.heroes[h].chips.remove(idx);
            self.log(
                Tone::Bad,
                format!(
                    "The {} crumbles to ash and burns {} for {dmg}!",
                    s.sigil.name(),
                    self.heroes[h].name
                ),
            );
            self.hurt_hero(h, dmg, "chip backlash");
            false
        }
    }

    // ---- Party helpers ----------------------------------------------------------------------

    pub fn leader_index(&self) -> usize {
        if self.heroes.get(self.leader).is_some_and(|h| h.alive) {
            self.leader
        } else {
            self.living_heroes().first().copied().unwrap_or(0)
        }
    }

    /// Give an item to the first hero (leader first) with room. Leftovers go to the floor.
    pub fn give_item(&mut self, item: Item) {
        let leader = self.leader_index();
        let mut order = vec![leader];
        order.extend(self.living_heroes().into_iter().filter(|h| *h != leader));
        let mut item = item;
        for h in order {
            match self.heroes[h].store(item) {
                Ok(()) => {
                    self.events.push(Event::Loot);
                    return;
                }
                Err(back) => item = back,
            }
        }
        let name = item.name();
        let is_armor = item.slot() == Slot::Armor;
        self.floor.entry(self.pos).or_default().push(item);
        self.log(
            Tone::Info,
            if is_armor {
                format!("{name} is left on the floor (already wearing armor — swap it in the inventory).")
            } else {
                format!("No room to carry {name}; it is left on the floor.")
            },
        );
    }

    pub fn gain_scrip(&mut self, amount: u32) {
        self.scrip += amount;
        self.stats.scrip_earned += amount;
        self.events.push(Event::Loot);
    }

    pub fn find_item(&self, f: impl Fn(&Item) -> bool) -> Option<(usize, InvSlot)> {
        for (h, hero) in self.heroes.iter().enumerate().filter(|(_, h)| h.alive) {
            for (i, it) in hero.weapons.iter().enumerate() {
                if f(it) {
                    return Some((h, InvSlot::Weapon(i)));
                }
            }
            for (i, it) in hero.chips.iter().enumerate() {
                if f(it) {
                    return Some((h, InvSlot::Chip(i)));
                }
            }
            for (i, it) in hero.implants.iter().enumerate() {
                if f(it) {
                    return Some((h, InvSlot::Implant(i)));
                }
            }
            for (i, it) in hero.pack.iter().enumerate() {
                if f(it) {
                    return Some((h, InvSlot::Pack(i)));
                }
            }
            if let Some(a) = &hero.armor
                && f(a)
            {
                return Some((h, InvSlot::Armor));
            }
        }
        None
    }

    pub fn item_at(&self, h: usize, slot: InvSlot) -> Option<&Item> {
        let hero = self.heroes.get(h)?;
        match slot {
            InvSlot::Weapon(i) => hero.weapons.get(i),
            InvSlot::Chip(i) => hero.chips.get(i),
            InvSlot::Implant(i) => hero.implants.get(i),
            InvSlot::Pack(i) => hero.pack.get(i),
            InvSlot::Armor => hero.armor.as_ref(),
        }
    }

    pub fn take_item(&mut self, h: usize, slot: InvSlot) -> Option<Item> {
        let hero = self.heroes.get_mut(h)?;
        match slot {
            InvSlot::Weapon(i) if i < hero.weapons.len() => Some(hero.weapons.remove(i)),
            InvSlot::Chip(i) if i < hero.chips.len() => Some(hero.chips.remove(i)),
            InvSlot::Implant(i) if i < hero.implants.len() => Some(hero.implants.remove(i)),
            InvSlot::Pack(i) if i < hero.pack.len() => Some(hero.pack.remove(i)),
            InvSlot::Armor => hero.armor.take(),
            _ => None,
        }
    }

    /// Remove the first item matching `f` from any living hero.
    pub fn consume_item(&mut self, f: impl Fn(&Item) -> bool) -> Option<Item> {
        let (h, slot) = self.find_item(f)?;
        self.take_item(h, slot)
    }

    pub fn has_trophy(&self, f: impl Fn(&Trophy) -> bool) -> bool {
        self.trophies.iter().any(f)
    }
    pub fn take_trophy(&mut self, f: impl Fn(&Trophy) -> bool) -> Option<Trophy> {
        let i = self.trophies.iter().position(f)?;
        Some(self.trophies.remove(i))
    }

    // ---- Progression ------------------------------------------------------------------------

    pub fn record_kill(&mut self, id: u8) {
        self.stats.kills += 1;
        *self.stats.kill_counts.entry(id).or_default() += 1;
        self.trophies.push(Trophy::Monster(id));
        let hp = crate::bestiary::monster(id).map(|m| m.hp).unwrap_or(4);
        self.gain_xp(1 + (hp.max(1) as u32) / 4);
    }

    /// Experience needed for the next party level.
    pub fn xp_needed(&self) -> u32 {
        8 + 4 * self.stats.rank
    }

    pub fn gain_xp(&mut self, n: u32) {
        self.stats.xp += n;
    }

    pub fn check_level_up(&mut self) {
        if self.stats.xp >= self.xp_needed() && matches!(self.phase, Phase::Exploring) {
            self.stats.xp -= self.xp_needed();
            self.stats.rank += 1;
            self.log(
                Tone::Good,
                "Experience pays off — the party grows stronger!".into(),
            );
            self.level_up_party(true);
        }
    }

    /// Level-up for every living hero; then (optionally) the shop.
    pub fn level_up_party(&mut self, then_shop: bool) {
        let mut lines = vec![];
        for h in self.living_heroes() {
            let line = self.level_up_hero(h);
            lines.push(line);
        }
        self.events.push(Event::LevelUp);
        self.phase = Phase::LevelUp(LevelUpReport { lines, then_shop });
    }

    pub fn level_up_hero(&mut self, h: usize) -> String {
        let mut gains = vec![];
        for a in Ability::ALL {
            let roll = self.rng.die(6) as i32;
            let current = self.heroes[h].abilities.get(a) as i32;
            if roll > current && current < ABILITY_MAX as i32 {
                self.heroes[h].abilities.adjust(a, 1);
                gains.push(format!("{} +1 (rolled {roll})", a.short()));
            }
        }
        let luck = self.rng.die(4) as u8;
        let hero = &mut self.heroes[h];
        hero.level += 1;
        hero.max_hp += 1;
        hero.hp = hero.max_hp;
        hero.luck = hero.luck.saturating_add(luck);
        hero.remove_condition(|c| matches!(c, Condition::Static | Condition::Contaminated));
        let gains = if gains.is_empty() {
            "no ability gains".to_string()
        } else {
            gains.join(", ")
        };
        let line = format!(
            "{} reaches level {}: {gains}; max HP {} (restored); +{luck} Luck.",
            hero.name, hero.level, hero.max_hp
        );
        self.log(Tone::Good, line.clone());
        line
    }

    pub fn boss_defeated(&mut self, id: u8) {
        self.stats.bosses.push(id);
        self.dungeon.boss_defeated = true;
        self.events.push(Event::Victory);
        let def = crate::bestiary::boss(id);
        let name = def.map(|b| b.name).unwrap_or("The guardian");
        self.log(
            Tone::Story,
            format!("{name} is down! The sector goes quiet, and the deeper stairs unlock."),
        );
        if def.is_some_and(|b| b.tier as u32 >= FINAL_DEPTH) {
            // Boss index 8 is the Warden-General, 9 the Hush Incarnate.
            self.pending_ending = Some(if id == 8 {
                Ending::Claimed
            } else {
                Ending::Severed
            });
        }
        self.pending_victory = true;
        self.level_up_party(true);
    }

    pub fn open_outfitter(&mut self) {
        let stock: Vec<Item> = crate::treasure::shop_stock()
            .into_iter()
            .chain([crate::treasure::ration(), crate::treasure::chit()])
            .collect();
        self.phase = Phase::Shop(Shop {
            kind: ShopKind::Outfitter,
            stock,
            buy_rate: 100,
            buys: true,
        });
    }

    pub fn party_wiped(&mut self) {
        self.phase = Phase::GameOver;
        self.companions.clear();
    }

    /// Return to the previous tile after escaping.
    pub fn retreat(&mut self) {
        let back = self.prev_pos;
        if back != self.pos && self.dungeon.tile(back).is_some() {
            self.pos = back;
            self.log(Tone::Info, "You fall back to the previous chamber.".into());
        }
    }

    // ---- Dispatcher -------------------------------------------------------------------------

    pub fn apply(&mut self, action: Action) {
        match (&self.phase, action) {
            (_, Action::SelectLeader(i)) => {
                if self.heroes.get(i).is_some_and(|h| h.alive) {
                    self.leader = i;
                }
            }
            (Phase::Combat(_), Action::Combat(a)) => self.combat_action(a),
            (Phase::Combat(_), Action::UseItem { .. }) => {}
            (Phase::Exploring, Action::Move(d)) => self.move_dir(d),
            (Phase::Exploring, Action::Interact) => self.interact(),
            (Phase::Exploring, Action::Search) => self.search_floor(),
            (Phase::Exploring, Action::Unlock(d, m)) => self.unlock_door(d, m),
            (Phase::Exploring, Action::Peek(d, m)) => self.peek(d, m),
            (Phase::Exploring, Action::BreakWall(d)) => self.break_wall(d),
            (Phase::Exploring | Phase::Scene(_), Action::UseItem { hero, item }) => {
                if self.heroes.get(hero).is_some_and(|h| h.alive) {
                    self.use_pack_item(hero, item, false);
                }
            }
            (Phase::Exploring, Action::CastLight { hero, chip }) => self.cast_light(hero, chip),
            (Phase::Exploring | Phase::Scene(_) | Phase::Shop(_), Action::Drop { hero, slot }) => {
                self.drop_item(hero, slot)
            }
            (
                Phase::Exploring | Phase::Scene(_) | Phase::Shop(_),
                Action::Give { hero, slot, to },
            ) => self.transfer(hero, slot, to),
            (Phase::Scene(_), Action::Choose(code)) => self.scene_choose(code),
            (Phase::Shop(_), Action::Buy { index, hero }) => self.buy(index, hero),
            (Phase::Shop(_), Action::Sell { hero, slot }) => self.sell(hero, slot),
            (Phase::Shop(_), Action::Continue) => self.close_shop(),
            (Phase::LevelUp(r), Action::Continue) => {
                if r.then_shop {
                    self.open_outfitter();
                } else {
                    self.phase = Phase::Exploring;
                }
            }
            (Phase::Victory, Action::Continue) => {
                self.phase = Phase::Exploring;
                self.log(
                    Tone::Info,
                    "You may keep exploring. A stairwell leads deeper from the guardian's chamber."
                        .into(),
                );
            }
            (Phase::Victory | Phase::Exploring, Action::Descend) => self.descend(),
            (Phase::GameOver, Action::Recruit(hero)) => self.recruit(*hero),
            _ => {}
        }
    }

    fn close_shop(&mut self) {
        if let Phase::Shop(s) = &self.phase
            && matches!(s.kind, ShopKind::Contact(_) | ShopKind::Site(_))
        {
            let stock = s.stock.clone();
            self.contact_shop_closed(stock);
        }
        if self.pending_victory {
            self.pending_victory = false;
            self.phase = match self.pending_ending.take() {
                Some(e) => Phase::Ended(e),
                None => Phase::Victory,
            };
        } else {
            self.phase = Phase::Exploring;
        }
    }

    fn buy(&mut self, index: usize, hero: usize) {
        let Phase::Shop(shop) = &self.phase else {
            return;
        };
        let Some(item) = shop.stock.get(index).cloned() else {
            return;
        };
        let outfitter = shop.kind == ShopKind::Outfitter;
        if self.scrip < item.value {
            self.log(Tone::Info, "Not enough scrip.".into());
            return;
        }
        if !self.heroes.get(hero).is_some_and(|h| h.alive) {
            return;
        }
        let slot = item.slot();
        if slot == Slot::Armor {
            // Buying armor swaps out the old suit (sold back at the shop's rate if it buys).
            if let Some(old) = self.heroes[hero].armor.take() {
                self.floor.entry(self.pos).or_default().push(old.clone());
                self.log(
                    Tone::Info,
                    format!(
                        "{} sets the old {} aside on the floor.",
                        self.heroes[hero].name,
                        old.name()
                    ),
                );
            }
        }
        match self.heroes[hero].store(item.clone()) {
            Ok(()) => {
                self.scrip -= item.value;
                self.log(
                    Tone::Loot,
                    format!(
                        "{} buys {} for {} scrip.",
                        self.heroes[hero].name,
                        item.name(),
                        item.value
                    ),
                );
                self.events.push(Event::Loot);
                if !outfitter && let Phase::Shop(s) = &mut self.phase {
                    s.stock.remove(index);
                }
            }
            Err(_) => self.log(
                Tone::Info,
                format!("{} has no room for that.", self.heroes[hero].name),
            ),
        }
    }

    fn sell(&mut self, hero: usize, slot: InvSlot) {
        let Phase::Shop(shop) = &self.phase else {
            return;
        };
        if !shop.buys {
            self.log(Tone::Info, "This merchant only sells.".into());
            return;
        }
        let rate = shop.buy_rate;
        let Some(item) = self.take_item(hero, slot) else {
            return;
        };
        let price = item.value * rate / 100;
        self.scrip += price;
        self.log(
            Tone::Loot,
            format!("Sold {} for {price} scrip.", item.name()),
        );
        self.events.push(Event::Loot);
    }

    fn drop_item(&mut self, hero: usize, slot: InvSlot) {
        if let Some(item) = self.take_item(hero, slot) {
            self.log(
                Tone::Info,
                format!("{} drops {}.", self.heroes[hero].name, item.name()),
            );
            self.floor.entry(self.pos).or_default().push(item);
        }
    }

    fn transfer(&mut self, hero: usize, slot: InvSlot, to: usize) {
        if hero == to || !self.heroes.get(to).is_some_and(|h| h.alive) {
            return;
        }
        let Some(item) = self.item_at(hero, slot).cloned() else {
            return;
        };
        if slot == InvSlot::Armor || item.slot() == Slot::Armor {
            // Armor swaps between the two heroes.
            let theirs = self.heroes[to].armor.take();
            let mine = self.heroes[hero].armor.take();
            self.heroes[to].armor = mine;
            self.heroes[hero].armor = theirs;
            return;
        }
        if !self.heroes[to].has_room(item.slot()) {
            self.log(Tone::Info, format!("{} has no room.", self.heroes[to].name));
            return;
        }
        if let Some(item) = self.take_item(hero, slot) {
            let _ = self.heroes[to].store(item);
        }
    }

    fn descend(&mut self) {
        if !self.dungeon.boss_defeated {
            return;
        }
        let depth = self.dungeon.depth + 1;
        self.stats.delves_completed += 1;
        self.dungeon = Dungeon::new(depth, &mut self.rng);
        self.pos = ENTRANCE;
        self.prev_pos = ENTRANCE;
        self.floor.clear();
        self.flags.lumen_ward = false;
        self.flags.cloak_tiles = 0;
        self.phase = Phase::Exploring;
        self.log(Tone::Story, format!("You descend to depth {depth}. The lumen runs thicker and the Hush louder (monsters +{} HP).", depth - 1));
    }

    fn recruit(&mut self, mut hero: Hero) {
        hero.id = self.next_hero_id;
        self.next_hero_id += 1;
        let name = hero.name.clone();
        self.heroes.retain(|h| h.alive);
        self.heroes.push(hero);
        self.leader = self.heroes.len() - 1;
        self.pos = ENTRANCE;
        self.prev_pos = ENTRANCE;
        self.phase = Phase::Exploring;
        self.log(Tone::Story, format!("{name} drops into the Grid, following the trail of the fallen. Their gear may still lie where they died."));
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::GameOver | Phase::Ended(_))
    }

    /// Hit points healed by a full restoration effect for all heroes.
    pub fn heal_all_full(&mut self) {
        for h in self.living_heroes() {
            let amount = self.heroes[h].max_hp;
            let healed = self.heroes[h].heal(amount);
            self.heroes[h]
                .remove_condition(|c| matches!(c, Condition::Contaminated | Condition::Static));
            if healed > 0 {
                self.events.push(Event::HeroHealed {
                    hero: h,
                    amount: healed,
                });
            }
        }
    }

    pub fn roll(&mut self, d: Dice) -> i32 {
        self.rng.roll_total(d)
    }
}

// ---- Save / load ------------------------------------------------------------------------------

#[derive(Debug)]
pub enum SaveError {
    Format(String),
    Version(u32),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Format(e) => write!(f, "save data is unreadable: {e}"),
            SaveError::Version(v) => write!(f, "save version {v} is not supported"),
        }
    }
}

impl Game {
    pub fn to_save(&self) -> Result<String, SaveError> {
        serde_json::to_string(self).map_err(|e| SaveError::Format(e.to_string()))
    }
    pub fn from_save(data: &str) -> Result<Game, SaveError> {
        let g: Game = serde_json::from_str(data).map_err(|e| SaveError::Format(e.to_string()))?;
        if g.version != SAVE_VERSION {
            return Err(SaveError::Version(g.version));
        }
        Ok(g)
    }
}
