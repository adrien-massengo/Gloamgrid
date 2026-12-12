//! Data-driven scenarios: **sites** (scripted rooms) and **contacts** (people met in the Grid).
//!
//! A [`Scenario`] is pure static data: a description, mandatory effects that fire on first entry,
//! and optional player [`Opt`]ions. Every effect is an [`Eff`] interpreted by [`Game::run_fx`], so
//! all rules (tests, damage, loot, fights, shops, quests) stay in this crate and are testable.
//!
//! Authoring rules
//! * Effects run in order. [`Eff::Fight`], [`Eff::Boss`] and [`Eff::Shop`] hand control to another
//!   phase, so they must be the **last** effect of a list; use `after` to name the follow-up list
//!   (an index into `Scenario::afters`) that runs when the fight is won.
//! * Option codes are `1 + index`; code 0 is always "Leave".
//! * Quest progress lives in the tile's `stage` and in global facts (`Eff::Fact` / `Req::Fact`).

use crate::bestiary::{self, Special, Tag};
use crate::combat::{AfterVictory, Enemy, EnemySource};
use crate::encounter::{Encounter, SiteState};
use crate::game::Trophy;
use crate::game::{Choice, Event, Game, Phase, SceneKind, Shop, ShopKind, Tone};
use crate::hero::{Companion, CompanionKind, Condition};
use crate::items::{Item, ItemKind, Reach, Slot};
use crate::rng::Dice;
use crate::stats::{Ability, DEFAULT_DR};
use crate::treasure;

pub type Fx = &'static [Eff];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// The party leader.
    Leader,
    /// Every living hero (each in turn when used as a test subject).
    All,
    /// One random living hero.
    Random,
    /// The hero currently being tested (inside `Test` branches).
    Ctx,
    /// The living hero with the best modifier in an ability.
    Best(Ability),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pool {
    Any,
    Weapon,
    Armor,
    Chip,
    Stim,
    Implant,
}

/// What an item must be to satisfy `Req::Item` / `Eff::Take`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    Edged,
    Ranged,
    Weapon,
    Chip,
    Stim,
    Implant,
    Armor,
    Salvage,
    Food,
    Shield,
    Named(&'static str),
}

impl Match {
    pub fn test(&self, it: &Item) -> bool {
        match self {
            Match::Edged => matches!(&it.kind, ItemKind::Weapon(w) if w.edged),
            Match::Ranged => matches!(&it.kind, ItemKind::Weapon(w) if w.reach == Reach::Ranged),
            Match::Weapon => matches!(it.kind, ItemKind::Weapon(_)),
            Match::Chip => matches!(it.kind, ItemKind::Chip(_)),
            Match::Stim => it.is_potion(),
            Match::Implant => matches!(it.kind, ItemKind::Implant(_)),
            Match::Armor => matches!(it.kind, ItemKind::Armor { .. }),
            Match::Salvage => matches!(it.kind, ItemKind::Salvage),
            Match::Food => matches!(it.kind, ItemKind::NutrientBrick),
            Match::Shield => matches!(it.kind, ItemKind::ShieldCell { .. }),
            Match::Named(n) => it.name() == *n,
        }
    }
    pub fn describe(&self) -> String {
        match self {
            Match::Edged => "an edged weapon".into(),
            Match::Ranged => "a ranged weapon".into(),
            Match::Weapon => "a weapon".into(),
            Match::Chip => "a chip".into(),
            Match::Stim => "a stim".into(),
            Match::Implant => "an implant".into(),
            Match::Armor => "armor".into(),
            Match::Salvage => "salvage".into(),
            Match::Food => "a nutrient brick".into(),
            Match::Shield => "a shield cell".into(),
            Match::Named(n) => format!("a {n}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum FoeSpec {
    Monster(u8),
    /// A full group, rolling the monster's quantity die.
    Group(u8),
    /// A custom opponent. `armor` is a die size (0 = none).
    Custom {
        name: &'static str,
        hp: i32,
        armor: u8,
        attack: &'static str,
        dmg: Dice,
        special: Special,
    },
    /// The contact themselves turns hostile (only valid in contact scenarios).
    SelfContact {
        hp: i32,
        armor: u8,
        attack: &'static str,
        dmg: Dice,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct CompSpec {
    pub name: &'static str,
    pub hp: i32,
    pub dmg: Dice,
    pub armor: u8,
    pub kind: CompanionKind,
    /// Number of fights it stays for (0 = until it dies).
    pub fights: u8,
}

#[derive(Debug, Clone, Copy)]
pub enum Eff {
    /// A story/log line.
    Log(Tone, &'static str),
    Scrip(Dice),
    /// Lose scrip (never below zero).
    Pay(u32),
    /// Damage ignoring armor (traps, hazards).
    Hurt(Who, Dice),
    Heal(Who, Dice),
    HealFull(Who),
    Cond(Who, Condition),
    /// Remove harmful conditions.
    Purge(Who),
    /// Give a catalogue item by key (see `treasure::CATALOG`).
    Give(&'static str),
    GivePool(Pool),
    /// Remove one matching item from the party (first found).
    Take(Match),
    /// Remove a random non-armor item from the target.
    LoseRandom(Who),
    /// Permanent ability change (clamped).
    Stat(Who, Ability, i8),
    MaxHp(Who, i8),
    Luck(Who, i8),
    /// Progress toward the next party level (one point per monster-HP-equivalent).
    Xp(u8),
    LevelUp,
    /// Roll a d20+ability test for the subjects; run `pass` or `fail` with the hero as `Ctx`.
    Test {
        who: Who,
        ab: Ability,
        dr: i32,
        pass: Fx,
        fail: Fx,
    },
    /// Roll a die; the first row whose threshold is >= the roll runs.
    Roll {
        die: u8,
        rows: &'static [(u8, Fx)],
    },
    /// Start a fight. Must be last. `after` indexes `Scenario::afters` (run on victory).
    Fight {
        foes: &'static [FoeSpec],
        after: u8,
    },
    /// Replace the tile with a sector boss and fight. Must be last.
    Boss(u8),
    /// A companion joins the party.
    Ally(CompSpec),
    /// Remove companions of a kind (they turn on you / leave).
    Dismiss(CompanionKind),
    /// Set the tile's scenario stage.
    Stage(u8),
    /// The site is used up: no more options.
    Resolve,
    /// The contact leaves.
    Gone,
    /// Set a global fact (persists for the run).
    Fact(u8),
    /// Open a shop. Must be last. `stock` are catalogue keys; `random` extra random items.
    Shop {
        stock: &'static [&'static str],
        random: u8,
        buys: bool,
        rate: u8,
    },
    /// The next fight is joined by an echo that may help or hinder.
    Echo,
    /// Foes ignore the party for n chambers.
    Cloak(u8),
    /// Wall of light ward against the next monsters.
    Ward,
    /// Hand over a held trophy of this tag.
    TakeTrophy(Tag),
}

#[derive(Debug, Clone, Copy)]
pub enum Req {
    Scrip(u32),
    Item(Match),
    /// Stage is exactly n.
    Stage(u8),
    /// Stage is below n.
    StageBelow(u8),
    Fact(u8),
    NoFact(u8),
    /// The leader's modifier is at least n.
    Ability(Ability, i8),
    /// The party has more than one living hero.
    Party,
    /// Some hero holds a trophy of the tag.
    Trophy(Tag),
    /// Some hero carries an implant.
    Cyber,
    /// The party has a companion of this kind.
    Companion(CompanionKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Once {
    Never,
    /// Once per tile.
    Tile,
    /// Once per hero (the leader at the time).
    Hero,
}

pub struct Opt {
    pub label: &'static str,
    pub hint: &'static str,
    pub req: &'static [Req],
    pub once: Once,
    pub eff: Fx,
}

pub struct Scenario {
    pub name: &'static str,
    /// Subtitle: role of a contact, or the kind of site.
    pub sub: &'static str,
    pub desc: &'static str,
    /// Rules summary shown to the player.
    pub effect: &'static str,
    /// Sector range in which it can be generated (inclusive).
    pub tiers: (u8, u8),
    /// Mandatory effects on first entry.
    pub enter: Fx,
    pub options: &'static [Opt],
    /// Follow-up effect lists that run after won fights.
    pub afters: &'static [Fx],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Site,
    Contact,
}

pub fn table(kind: Kind) -> &'static [Scenario] {
    match kind {
        Kind::Site => crate::sites::SITES,
        Kind::Contact => crate::contacts::CONTACTS,
    }
}

pub fn get(kind: Kind, id: u8) -> &'static Scenario {
    let t = table(kind);
    &t[(id as usize).min(t.len() - 1)]
}

/// Pick a scenario id valid for the sector depth.
pub fn random_id(rng: &mut crate::rng::Rng, kind: Kind, depth: u32) -> u8 {
    let t = table(kind);
    let ok: Vec<u8> = (0..t.len() as u8)
        .filter(|i| {
            t[*i as usize].tiers.0 as u32 <= depth && depth <= t[*i as usize].tiers.1 as u32
        })
        .collect();
    if ok.is_empty() {
        rng.index(t.len()) as u8
    } else {
        ok[rng.index(ok.len())]
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    kind: Kind,
    id: u8,
    hero: Option<usize>,
}

fn scene_kind(kind: Kind, id: u8) -> SceneKind {
    match kind {
        Kind::Site => SceneKind::Site(id),
        Kind::Contact => SceneKind::Contact(id),
    }
}

impl Req {
    /// Stage and fact gates hide an option; resource gates only disable it.
    fn is_gate(&self) -> bool {
        matches!(
            self,
            Req::Stage(_) | Req::StageBelow(_) | Req::Fact(_) | Req::NoFact(_)
        )
    }
    fn describe(&self) -> String {
        match self {
            Req::Scrip(n) => format!("Needs {n} scrip."),
            Req::Item(m) => format!("Needs {}.", m.describe()),
            Req::Ability(a, n) => format!("Needs {} {:+} or better.", a.short(), n),
            Req::Party => "Needs a party of two or more.".into(),
            Req::Trophy(t) => format!("Needs a {} trophy.", t.name()),
            Req::Cyber => "Needs an implant.".into(),
            Req::Companion(_) => "Needs a companion.".into(),
            _ => String::new(),
        }
    }
}

impl Game {
    // ---- State access -----------------------------------------------------------------------

    fn sc_state(&self) -> SiteState {
        match self.dungeon.tile(self.pos).map(|t| &t.encounter) {
            Some(Encounter::Site { state, .. }) | Some(Encounter::Contact { state, .. }) => {
                state.clone()
            }
            _ => SiteState::default(),
        }
    }

    fn sc_state_mut(&mut self, f: impl FnOnce(&mut SiteState)) {
        if let Some(Encounter::Site { state, .. } | Encounter::Contact { state, .. }) =
            self.dungeon.tile_mut(self.pos).map(|t| &mut t.encounter)
        {
            f(state);
        }
    }

    pub(crate) fn wipe_check(&mut self) {
        if self.living_heroes().is_empty() {
            self.party_wiped();
        }
    }

    fn interrupted(&self) -> bool {
        !matches!(self.phase, Phase::Exploring | Phase::Scene(_))
    }

    // ---- Entry --------------------------------------------------------------------------------

    /// Called when the party steps into a site or contact tile.
    pub(crate) fn scenario_enter(&mut self, kind: Kind, id: u8) {
        let sc = get(kind, id);
        let st = self.sc_state();
        if st.gone || (kind == Kind::Site && st.resolved) {
            return;
        }
        if st.entered {
            self.log(Tone::Info, format!("{} is still here.", sc.name));
            return;
        }
        self.sc_state_mut(|s| s.entered = true);
        self.log(Tone::Story, format!("{} — {}", sc.name, sc.desc));
        if kind == Kind::Contact {
            self.events.push(Event::Step);
        }
        let c = Ctx {
            kind,
            id,
            hero: None,
        };
        if !self.run_fx(sc.enter, c) {
            return;
        }
        if matches!(self.phase, Phase::Exploring) && self.has_visible_options(kind, id) {
            self.open_scene(scene_kind(kind, id));
        }
    }

    pub(crate) fn has_visible_options(&self, kind: Kind, id: u8) -> bool {
        let st = self.sc_state();
        !st.gone && !st.resolved && !self.visible_options(kind, id).is_empty()
    }

    fn visible_options(&self, kind: Kind, id: u8) -> Vec<(usize, &'static Opt, bool, String)> {
        let sc = get(kind, id);
        let st = self.sc_state();
        let leader = self.leader_index();
        let mut out = vec![];
        for (i, o) in sc.options.iter().enumerate() {
            if o.once == Once::Tile && st.used & (1 << i) != 0 {
                continue;
            }
            if o.once == Once::Hero
                && self
                    .heroes
                    .get(leader)
                    .is_some_and(|h| h.used_once.contains(&self.once_key(kind, id, i)))
            {
                continue;
            }
            if o.req.iter().any(|r| r.is_gate() && !self.req_ok(r, &st)) {
                continue;
            }
            let missing = o.req.iter().find(|r| !self.req_ok(r, &st));
            let (enabled, hint) = match missing {
                Some(r) => (false, r.describe()),
                None => (true, o.hint.to_string()),
            };
            out.push((i, o, enabled, hint));
        }
        out
    }

    fn once_key(&self, kind: Kind, id: u8, opt: usize) -> String {
        format!("{kind:?}:{id}:{}:{opt}", self.pos.key())
    }

    fn req_ok(&self, r: &Req, st: &SiteState) -> bool {
        match *r {
            Req::Scrip(n) => self.scrip >= n,
            Req::Item(m) => self.find_item(|i| m.test(i)).is_some(),
            Req::Stage(n) => st.stage == n,
            Req::StageBelow(n) => st.stage < n,
            Req::Fact(f) => self.flags.facts.contains(&f),
            Req::NoFact(f) => !self.flags.facts.contains(&f),
            Req::Ability(a, n) => self.heroes.get(self.leader_index()).is_some_and(|h| h.ability(a) >= n as i32),
            Req::Party => self.living_heroes().len() > 1,
            Req::Trophy(t) => self.trophies.iter().any(|x| matches!(x, Trophy::Monster(id) if bestiary::monster(*id).is_some_and(|m| m.tag == t))),
            Req::Cyber => self.heroes.iter().any(|h| h.alive && !h.implants.is_empty()),
            Req::Companion(k) => self.companions.iter().any(|c| c.kind == k),
        }
    }

    pub fn scenario_choices(&self, kind: Kind, id: u8) -> Vec<Choice> {
        self.visible_options(kind, id)
            .into_iter()
            .map(|(i, o, enabled, hint)| Choice::new(1 + i as u16, o.label, hint).enabled(enabled))
            .collect()
    }

    pub(crate) fn scenario_choose(&mut self, kind: Kind, id: u8, code: u16) {
        let i = (code as usize).wrapping_sub(1);
        let Some(opt) = get(kind, id).options.get(i) else {
            return;
        };
        let Some((_, _, enabled, _)) = self
            .visible_options(kind, id)
            .into_iter()
            .find(|(j, ..)| *j == i)
        else {
            return;
        };
        if !enabled {
            return;
        }
        match opt.once {
            Once::Tile => self.sc_state_mut(|s| s.used |= 1 << i),
            Once::Hero => {
                let l = self.leader_index();
                let key = self.once_key(kind, id, i);
                self.heroes[l].used_once.push(key);
            }
            Once::Never => {}
        }
        self.run_fx(
            opt.eff,
            Ctx {
                kind,
                id,
                hero: None,
            },
        );
        // Keep the scene open while options remain; otherwise return to exploring.
        if matches!(self.phase, Phase::Scene(_)) && !self.has_visible_options(kind, id) {
            self.close_scene();
        }
    }

    /// After a won fight started by a scenario.
    pub(crate) fn resume_scenario(&mut self, kind: Kind, id: u8, after: u8) {
        let sc = get(kind, id);
        if let Some(fx) = sc.afters.get(after as usize) {
            self.run_fx(
                fx,
                Ctx {
                    kind,
                    id,
                    hero: None,
                },
            );
        }
        if matches!(self.phase, Phase::Exploring) && self.has_visible_options(kind, id) {
            self.open_scene(scene_kind(kind, id));
        }
    }

    /// A contact was killed in a fight.
    pub(crate) fn contact_killed(&mut self, id: u8) {
        self.sc_state_mut(|s| {
            s.gone = true;
            s.resolved = true;
        });
        self.trophies.push(Trophy::Contact(id));
        self.log(
            Tone::Danger,
            format!("{} is dead.", get(Kind::Contact, id).name),
        );
    }

    /// The shop of a contact closed: remember the remaining stock.
    pub(crate) fn contact_shop_closed(&mut self, stock: Vec<Item>) {
        self.sc_state_mut(|s| {
            s.stock = stock;
            s.stocked = true;
        });
    }

    // ---- Interpreter --------------------------------------------------------------------------

    fn who(&mut self, w: Who, c: Ctx) -> Vec<usize> {
        let live = self.living_heroes();
        match w {
            Who::Leader => vec![self.leader_index()],
            Who::All => live,
            Who::Random => {
                if live.is_empty() {
                    vec![]
                } else {
                    vec![live[self.rng.index(live.len())]]
                }
            }
            Who::Ctx => c
                .hero
                .into_iter()
                .filter(|h| self.heroes.get(*h).is_some_and(|x| x.alive))
                .collect(),
            Who::Best(a) => live
                .iter()
                .copied()
                .max_by_key(|h| self.heroes[*h].ability(a))
                .into_iter()
                .collect(),
        }
    }

    /// Run an effect list. Returns false when control passed to another phase (fight, shop,
    /// defeat) and the caller must not continue.
    fn run_fx(&mut self, fx: Fx, c: Ctx) -> bool {
        for e in fx {
            self.run_eff(e, c);
            if self.interrupted() || self.living_heroes().is_empty() {
                self.wipe_check();
                return false;
            }
        }
        true
    }

    fn foe(&mut self, spec: &FoeSpec, c: Ctx) -> Vec<Enemy> {
        let armor = |a: u8| if a == 0 { None } else { Some(Dice::d(a)) };
        match *spec {
            FoeSpec::Monster(id) => vec![self.make_monster(id)],
            FoeSpec::Group(id) => self.make_monster_group(id),
            FoeSpec::Custom {
                name,
                hp,
                armor: a,
                attack,
                dmg,
                special,
            } => {
                let hp = (hp + self.rules.difficulty.enemy_hp_bonus()).max(1);
                let mut e = self.make_custom(name, hp, armor(a), attack, dmg, EnemySource::Other);
                e.special = special;
                vec![e]
            }
            FoeSpec::SelfContact {
                hp,
                armor: a,
                attack,
                dmg,
            } => {
                let name = get(c.kind, c.id).name;
                let hp = (hp + self.rules.difficulty.enemy_hp_bonus()).max(1);
                vec![self.make_custom(name, hp, armor(a), attack, dmg, EnemySource::Contact(c.id))]
            }
        }
    }

    fn run_eff(&mut self, e: &Eff, c: Ctx) {
        match *e {
            Eff::Log(tone, s) => self.log(tone, s.to_string()),
            Eff::Scrip(d) => {
                let n = self.roll(d).max(0) as u32;
                self.gain_scrip(n);
                self.log(Tone::Loot, format!("+{n} scrip."));
            }
            Eff::Pay(n) => {
                let n = n.min(self.scrip);
                self.scrip -= n;
                if n > 0 {
                    self.log(Tone::Info, format!("{n} scrip changes hands."));
                }
            }
            Eff::Hurt(w, d) => {
                self.events.push(Event::Trap);
                for h in self.who(w, c) {
                    let n = self.roll(d);
                    self.hurt_hero(h, n, get(c.kind, c.id).name);
                }
            }
            Eff::Heal(w, d) => {
                for h in self.who(w, c) {
                    let n = self.roll(d);
                    let got = self.heroes[h].heal(n);
                    self.events.push(Event::HeroHealed { hero: h, amount: got });
                    self.log(Tone::Good, format!("{} recovers {got} HP.", self.heroes[h].name));
                }
            }
            Eff::HealFull(w) => {
                for h in self.who(w, c) {
                    let missing = self.heroes[h].max_hp - self.heroes[h].hp;
                    let got = self.heroes[h].heal(missing);
                    self.events.push(Event::HeroHealed { hero: h, amount: got });
                    self.log(Tone::Good, format!("{} is restored to full health.", self.heroes[h].name));
                }
            }
            Eff::Cond(w, cond) => {
                for h in self.who(w, c) {
                    self.heroes[h].add_condition(cond);
                    self.log(Tone::Bad, format!("{}: {}.", self.heroes[h].name, cond.name()));
                }
            }
            Eff::Purge(w) => {
                for h in self.who(w, c) {
                    if self.heroes[h].remove_condition(|x| x.is_harmful()) {
                        self.log(Tone::Good, format!("{} is purged of every affliction.", self.heroes[h].name));
                    }
                }
            }
            Eff::Give(key) => {
                let it = treasure::item(key);
                self.log(Tone::Loot, format!("You acquire: {}.", it.name()));
                self.give_item(it);
            }
            Eff::GivePool(p) => {
                let depth = self.dungeon.depth;
                let it = match p {
                    Pool::Any => treasure::random_treasure(&mut self.rng, depth),
                    Pool::Weapon => treasure::random_weapon(&mut self.rng, depth),
                    Pool::Armor => treasure::random_armor(&mut self.rng, depth),
                    Pool::Chip => treasure::random_chip(&mut self.rng, depth),
                    Pool::Stim => treasure::random_stim(&mut self.rng, depth),
                    Pool::Implant => treasure::random_implant(&mut self.rng, depth),
                };
                self.log(Tone::Loot, format!("You acquire: {}.", it.name()));
                self.give_item(it);
            }
            Eff::Take(m) => {
                if let Some(it) = self.consume_item(|i| m.test(i)) {
                    self.log(Tone::Info, format!("Handed over: {}.", it.name()));
                }
            }
            Eff::LoseRandom(w) => {
                for h in self.who(w, c) {
                    let hero = &mut self.heroes[h];
                    let n = hero.weapons.len() + hero.chips.len() + hero.pack.len();
                    if n == 0 {
                        continue;
                    }
                    let mut k = self.rng.index(n);
                    let hero = &mut self.heroes[h];
                    let lost = if k < hero.weapons.len() {
                        hero.weapons.remove(k)
                    } else {
                        k -= hero.weapons.len();
                        if k < hero.chips.len() { hero.chips.remove(k) } else { hero.pack.remove(k - hero.chips.len()) }
                    };
                    self.log(Tone::Bad, format!("{} loses {}.", self.heroes[h].name, lost.name()));
                }
            }
            Eff::Stat(w, a, d) => {
                for h in self.who(w, c) {
                    self.heroes[h].abilities.adjust(a, d);
                    self.log(if d > 0 { Tone::Good } else { Tone::Bad }, format!("{} {:+} {}.", self.heroes[h].name, d, a.short()));
                }
            }
            Eff::MaxHp(w, d) => {
                for h in self.who(w, c) {
                    let hero = &mut self.heroes[h];
                    hero.max_hp = (hero.max_hp + d as i32).max(1);
                    hero.hp = hero.hp.min(hero.max_hp).max(1);
                    if d > 0 {
                        hero.hp = (hero.hp + d as i32).min(hero.max_hp);
                    }
                    self.log(if d > 0 { Tone::Good } else { Tone::Bad }, format!("{} {:+} max HP.", self.heroes[h].name, d));
                }
            }
            Eff::Luck(w, d) => {
                for h in self.who(w, c) {
                    let hero = &mut self.heroes[h];
                    hero.luck = (hero.luck as i32 + d as i32).clamp(0, 20) as u8;
                    self.log(Tone::Good, format!("{} {:+} Luck.", self.heroes[h].name, d));
                }
            }
            Eff::Xp(n) => {
                self.gain_xp(n as u32);
            }
            Eff::LevelUp => self.level_up_party(false),
            Eff::Test { who, ab, dr, pass, fail } => {
                let name = get(c.kind, c.id).name;
                for h in self.who(who, c) {
                    if !self.heroes[h].alive {
                        continue;
                    }
                    let t = self.test(h, ab, dr, name);
                    let ctx = Ctx { hero: Some(h), ..c };
                    if !self.run_fx(if t.success { pass } else { fail }, ctx) {
                        return;
                    }
                }
            }
            Eff::Roll { die, rows } => {
                let r = self.rng.die(die as u32) as u8;
                self.log(Tone::Roll, format!("d{die}: {r}"));
                if let Some((_, fx)) = rows.iter().find(|(t, _)| r <= *t) {
                    self.run_fx(fx, c);
                }
            }
            Eff::Fight { foes, after } => {
                let mut enemies = vec![];
                for f in foes {
                    enemies.extend(self.foe(f, c));
                }
                let kind = if c.kind == Kind::Site { 0 } else { 1 };
                self.start_combat(enemies, AfterVictory::Scenario { kind, id: c.id, after }, false);
            }
            Eff::Boss(id) => {
                let enc = self.boss_encounter(id);
                let enemies = match &enc {
                    Encounter::Boss { enemies, .. } => enemies.clone(),
                    _ => vec![],
                };
                if let Some(t) = self.dungeon.tile_mut(self.pos) {
                    t.encounter = enc;
                }
                self.events.push(Event::BossReveal);
                if let Some(b) = bestiary::boss(id) {
                    self.log(Tone::Story, format!("{} — {}", b.name, b.description));
                }
                self.start_combat(enemies, AfterVictory::Nothing, true);
            }
            Eff::Ally(s) => {
                let seed = self.rng.next_u32();
                let armor = if s.armor == 0 { None } else { Some(Dice::d(s.armor)) };
                let mut comp = Companion::fighter(s.name, s.hp, s.dmg, armor, s.kind, seed);
                comp.fights_left = if s.fights == 0 { None } else { Some(s.fights) };
                self.log(Tone::Good, format!("{} joins the party.", s.name));
                self.companions.push(comp);
            }
            Eff::Dismiss(k) => {
                let before = self.companions.len();
                self.companions.retain(|x| x.kind != k);
                if self.companions.len() != before {
                    self.log(Tone::Info, "A companion leaves.".into());
                }
            }
            Eff::Stage(n) => self.sc_state_mut(|s| s.stage = n),
            Eff::Resolve => self.sc_state_mut(|s| s.resolved = true),
            Eff::Gone => self.sc_state_mut(|s| {
                s.gone = true;
                s.resolved = true;
            }),
            Eff::Fact(f) => {
                self.flags.facts.insert(f);
            }
            Eff::Shop { stock, random, buys, rate } => {
                let st = self.sc_state();
                let items = if st.stocked {
                    st.stock
                } else {
                    let mut v: Vec<Item> = stock.iter().map(|k| treasure::item(k)).collect();
                    let depth = self.dungeon.depth;
                    for _ in 0..random {
                        v.push(treasure::random_treasure(&mut self.rng, depth));
                    }
                    v
                };
                self.phase = Phase::Shop(Shop { kind: if c.kind == Kind::Site { ShopKind::Site(c.id) } else { ShopKind::Contact(c.id) }, stock: items, buy_rate: rate as u32, buys });
            }
            Eff::Echo => self.flags.echo_pending = true,
            Eff::Cloak(n) => {
                self.flags.cloak_tiles = n;
                self.log(Tone::Good, format!("You slip into the background for {n} chambers."));
            }
            Eff::Ward => {
                self.flags.lumen_ward = true;
                self.log(Tone::Good, "A wall of light stands ready against the next monsters.".into());
            }
            Eff::TakeTrophy(t) => {
                if let Some(i) = self.trophies.iter().position(|x| matches!(x, Trophy::Monster(id) if bestiary::monster(*id).is_some_and(|m| m.tag == t))) {
                    self.trophies.remove(i);
                    self.log(Tone::Info, format!("You hand over a {} trophy.", t.name()));
                }
            }
        }
    }

    /// Validation of static data: every referenced key/id exists. Used by tests.
    pub fn validate_scenarios() -> Vec<String> {
        let mut errs = vec![];
        for kind in [Kind::Site, Kind::Contact] {
            for (id, sc) in table(kind).iter().enumerate() {
                let who = format!("{kind:?} {id} {}", sc.name);
                if sc.name.is_empty() || sc.desc.is_empty() || sc.effect.is_empty() {
                    errs.push(format!("{who}: missing text"));
                }
                if sc.tiers.0 < 1 || sc.tiers.1 > 5 || sc.tiers.0 > sc.tiers.1 {
                    errs.push(format!("{who}: bad tiers {:?}", sc.tiers));
                }
                if sc.options.len() > 12 {
                    errs.push(format!("{who}: too many options"));
                }
                let check = |fx: Fx, errs: &mut Vec<String>| check_fx(fx, sc, &who, errs);
                check(sc.enter, &mut errs);
                for o in sc.options {
                    check(o.eff, &mut errs);
                }
                for a in sc.afters {
                    check(a, &mut errs);
                }
            }
        }
        errs
    }
}

fn check_fx(fx: Fx, sc: &Scenario, who: &str, errs: &mut Vec<String>) {
    for (i, e) in fx.iter().enumerate() {
        let last = i + 1 == fx.len();
        match e {
            Eff::Give(k) if treasure::by_key(k).is_none() => {
                errs.push(format!("{who}: unknown item key {k}"))
            }
            Eff::Shop { stock, .. } => {
                for k in *stock {
                    if treasure::by_key(k).is_none() {
                        errs.push(format!("{who}: unknown shop key {k}"));
                    }
                }
                if !last {
                    errs.push(format!("{who}: Shop must be last"));
                }
            }
            Eff::Fight { foes, after } => {
                if !last {
                    errs.push(format!("{who}: Fight must be last"));
                }
                if (*after as usize) >= sc.afters.len() {
                    errs.push(format!("{who}: Fight after index {after} out of range"));
                }
                for f in *foes {
                    match f {
                        FoeSpec::Monster(id) | FoeSpec::Group(id)
                            if bestiary::monster(*id).is_none() =>
                        {
                            errs.push(format!("{who}: unknown monster {id}"))
                        }
                        _ => {}
                    }
                }
            }
            Eff::Boss(id) => {
                if bestiary::boss(*id).is_none() {
                    errs.push(format!("{who}: unknown boss {id}"));
                }
                if !last {
                    errs.push(format!("{who}: Boss must be last"));
                }
            }
            Eff::Test { pass, fail, .. } => {
                check_fx(pass, sc, who, errs);
                check_fx(fail, sc, who, errs);
            }
            Eff::Roll { rows, .. } => {
                for (_, f) in *rows {
                    check_fx(f, sc, who, errs);
                }
            }
            _ => {}
        }
    }
}

/// Default DR for tests written in data.
pub const DR: i32 = DEFAULT_DR;
/// Slot check helper kept for UI parity.
pub fn takes_slot(it: &Item, s: Slot) -> bool {
    it.slot() == s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn scenario_data_is_valid() {
        let errs = Game::validate_scenarios();
        assert!(errs.is_empty(), "{}", errs.join("\n"));
        assert!(
            crate::sites::SITES.len() >= 40,
            "need 40 sites, have {}",
            crate::sites::SITES.len()
        );
        assert!(
            crate::contacts::CONTACTS.len() >= 36,
            "need 36 contacts, have {}",
            crate::contacts::CONTACTS.len()
        );
        for kind in [Kind::Site, Kind::Contact] {
            for t in 1..=5u8 {
                let n = table(kind)
                    .iter()
                    .filter(|s| s.tiers.0 <= t && t <= s.tiers.1)
                    .count();
                assert!(n >= 6, "{kind:?}: sector {t} has only {n} scenarios");
            }
        }
    }

    /// Plays every option of every scenario (and a few follow-ups) to catch panics and stuck phases.
    #[test]
    fn every_scenario_option_is_playable() {
        use crate::encounter::{Encounter, SiteState};
        use crate::hero::{Archetype, Hero};
        use crate::rng::Rng;
        for kind in [Kind::Site, Kind::Contact] {
            for (id, sc) in table(kind).iter().enumerate() {
                let id = id as u8;
                for opt in 0..=sc.options.len() {
                    for depth_pick in 0..2u64 {
                        let mut rng = Rng::new(7 + id as u64 + depth_pick);
                        let heroes: Vec<Hero> = (0..2)
                            .map(|i| {
                                Hero::roll(
                                    &mut rng,
                                    i + 1,
                                    format!("H{i}"),
                                    Archetype::ALL[(i as usize + id as usize) % 6],
                                )
                            })
                            .collect();
                        let mut g = Game::new(
                            100 + id as u64 + depth_pick * 31,
                            heroes,
                            Default::default(),
                        );
                        g.scrip = 300;
                        let p = g.pos;
                        let enc = if kind == Kind::Site {
                            Encounter::Site {
                                id,
                                state: SiteState::default(),
                            }
                        } else {
                            Encounter::Contact {
                                id,
                                state: SiteState::default(),
                            }
                        };
                        g.dungeon.tile_mut(p).unwrap().encounter = enc;
                        g.scenario_enter(kind, id);
                        if opt > 0 && matches!(g.phase, Phase::Scene(_)) {
                            g.scenario_choose(kind, id, opt as u16);
                        }
                        // Must stay serialisable and in a valid phase.
                        let json = g.to_save().unwrap();
                        Game::from_save(&json).unwrap();
                    }
                }
            }
        }
    }
}
