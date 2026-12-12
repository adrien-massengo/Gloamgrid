//! Exploration: doors, locks, peeking, moving between tiles and triggering encounters.

use crate::combat::AfterVictory;
use crate::dungeon::{Dir, Exit, Pos, TileKind};
use crate::encounter::{Category, Encounter, SiteState, roll_category};
use crate::game::{Choice, Event, Game, PeekMethod, Phase, Scene, SceneKind, Tone, UnlockMethod};
use crate::hero::{CompanionKind, Condition};
use crate::items::{ItemKind, Sigil, WeaponSpecial};
use crate::rng::Dice;
use crate::scenario::{self, Kind};
use crate::stats::Ability;
use crate::treasure;

/// Brawn DR to force a locked door open.
pub const FORCE_DR: i32 = 14;
/// Focus DR for bypass rigs.
pub const BYPASS_DR: i32 = 10;

impl Game {
    pub fn move_dir(&mut self, d: Dir) {
        let Some(tile) = self.dungeon.tile(self.pos) else {
            return;
        };
        match tile.exit(d) {
            Exit::Wall => {}
            Exit::Door { locked: true } => {
                self.events.push(Event::DoorLocked);
                self.log(Tone::Info, format!("The {} door is locked.", d.name()));
            }
            Exit::Door { locked: false } => self.open_door(d),
            Exit::Open => {
                let to = self.pos.step(d);
                if self.dungeon.tile(to).is_some() {
                    self.enter(to);
                }
            }
        }
    }

    fn open_door(&mut self, d: Dir) {
        let from = self.pos;
        let to = from.step(d);
        self.events.push(Event::DoorOpened);
        if self.dungeon.tile(to).is_some() {
            // Previously peeked: the door simply opens.
            if let Some(t) = self.dungeon.tile_mut(from) {
                t.exits[d.index()] = Exit::Open;
            }
            if let Some(t) = self.dungeon.tile_mut(to) {
                t.exits[d.opposite().index()] = Exit::Open;
                t.peeked = false;
            }
            self.enter(to);
            return;
        }
        let at = self.reveal(from, d);
        // Chip of Light: non-boss monsters cannot pass the wall of light.
        let monsters = self
            .dungeon
            .tile(at)
            .is_some_and(|t| matches!(t.encounter, Encounter::Monsters { .. }));
        if monsters && self.flags.lumen_ward {
            self.flags.lumen_ward = false;
            if let Some(t) = self.dungeon.tile_mut(from) {
                t.exits[d.index()] = Exit::Door { locked: false };
                t.warded = false;
            }
            if let Some(t) = self.dungeon.tile_mut(at) {
                t.peeked = true;
            }
            self.log(Tone::Good, "Monsters lurch toward you — and recoil from your wall of light. You shut the door on them.".into());
            return;
        }
        self.enter(at);
    }

    /// Generate the tile beyond a door and roll its encounter.
    fn reveal(&mut self, from: Pos, d: Dir) -> Pos {
        let at = self
            .dungeon
            .generate_beyond(from, d, Encounter::Cleared, &mut self.rng);
        let corridor = self
            .dungeon
            .tile(at)
            .is_some_and(|t| t.kind == TileKind::Corridor);
        let enc = self.roll_encounter(corridor);
        if let Some(t) = self.dungeon.tile_mut(at) {
            t.encounter = enc;
        }
        at
    }

    pub fn roll_encounter(&mut self, corridor: bool) -> Encounter {
        let boss_available = !self.dungeon.boss_found;
        let cat = roll_category(
            &mut self.rng,
            corridor,
            self.dungeon.tiles_generated,
            boss_available,
        );
        match cat {
            Category::Empty => Encounter::Empty,
            Category::Site => Encounter::Site {
                id: scenario::random_id(&mut self.rng, Kind::Site, self.dungeon.depth),
                state: SiteState::default(),
            },
            Category::Treasure => Encounter::Treasure {
                item: Some(treasure::random_treasure(&mut self.rng, self.dungeon.depth)),
                scrip: 0,
            },
            Category::Contact => Encounter::Contact {
                id: scenario::random_id(&mut self.rng, Kind::Contact, self.dungeon.depth),
                state: SiteState::default(),
            },
            Category::Monster => {
                let id = crate::bestiary::random_monster(&mut self.rng, self.dungeon.depth);
                let enemies = self.make_monster_group(id);
                Encounter::Monsters { id, enemies }
            }
            Category::Boss => {
                let pool = crate::bestiary::bosses_for(self.dungeon.depth.clamp(1, 5) as u8);
                let id = pool[self.rng.index(pool.len())];
                self.boss_encounter(id)
            }
        }
    }

    pub fn boss_encounter(&mut self, id: u8) -> Encounter {
        self.dungeon.boss_found = true;
        let boss = self.make_boss(id);
        Encounter::Boss {
            id,
            enemies: vec![boss],
        }
    }

    /// Move the party into a tile and resolve what happens there.
    pub fn enter(&mut self, to: Pos) {
        self.prev_pos = self.pos;
        self.pos = to;
        self.stats.tiles_entered += 1;
        self.events.push(Event::Step);
        let first_visit = self.dungeon.tile(to).is_some_and(|t| !t.visited);
        if let Some(t) = self.dungeon.tile_mut(to) {
            t.visited = true;
            t.peeked = false;
        }
        self.per_tile_effects();
        if self.living_heroes().is_empty() {
            self.party_wiped();
            return;
        }
        let cloaked = self.flags.cloak_tiles > 0;
        if cloaked {
            self.flags.cloak_tiles -= 1;
        }
        let Some(tile) = self.dungeon.tile(to).cloned() else {
            return;
        };
        if first_visit {
            let kind = match tile.kind {
                TileKind::Room => "chamber",
                TileKind::Corridor => "corridor",
                TileKind::Entrance => "entrance",
            };
            if let Some(cat) = tile.encounter.category() {
                self.log(
                    Tone::Roll,
                    format!("A new {kind}. Encounter: {}.", cat.name()),
                );
            }
        }
        match tile.encounter {
            Encounter::Monsters { id, enemies } if !enemies.is_empty() => {
                self.stats.seen.insert(id);
                if cloaked {
                    self.log(
                        Tone::Good,
                        "The ghostcloak bends the scanners away. The monsters never look up."
                            .into(),
                    );
                } else {
                    self.start_combat(enemies, AfterVictory::Nothing, true);
                }
            }
            Encounter::Boss { id, enemies } if !enemies.is_empty() => {
                if let Some(b) = crate::bestiary::boss(id)
                    && first_visit
                {
                    self.events.push(Event::BossReveal);
                    self.log(
                        Tone::Story,
                        format!("PREPARE TO DIE. {} — {}", b.name, b.description),
                    );
                }
                self.start_combat(enemies, AfterVictory::Nothing, true);
            }
            Encounter::Site { id, .. } => self.scenario_enter(Kind::Site, id),
            // Strangers and treasure greet you on the first visit; afterwards use Interact.
            Encounter::Contact { id, state } if !state.gone => {
                if first_visit {
                    self.scenario_enter(Kind::Contact, id);
                } else {
                    self.log(
                        Tone::Info,
                        format!("{} is still here.", scenario::get(Kind::Contact, id).name),
                    );
                }
            }
            Encounter::Treasure { item: Some(_), .. } if first_visit => {
                self.open_scene(SceneKind::Treasure)
            }
            Encounter::Treasure { item: Some(_), .. } => {
                self.log(Tone::Info, "The treasure you left still waits here.".into())
            }
            Encounter::Empty if first_visit => {
                self.log(Tone::Info, "Silence. Dust. Nothing here.".into())
            }
            _ => {}
        }
        if matches!(self.phase, Phase::Exploring)
            && self.floor.get(&to).is_some_and(|f| !f.is_empty())
        {
            self.log(Tone::Info, "Something lies on the floor here.".into());
        }
    }

    fn per_tile_effects(&mut self) {
        for h in self.living_heroes() {
            let hero = &mut self.heroes[h];
            if hero.has_implant(crate::items::Implant::HemalPump) && hero.hp < hero.max_hp {
                hero.hp += 1;
            }
            let drain =
                hero.has(Condition::Contaminated) as i32 + hero.has(Condition::Leech) as i32;
            if drain > 0 && hero.hp > 1 {
                hero.hp = (hero.hp - drain).max(1);
                let name = hero.name.clone();
                self.events.push(Event::HeroHurt {
                    hero: h,
                    amount: drain,
                });
                self.log(
                    Tone::Bad,
                    format!("{name} weakens ({drain} HP) — the affliction spreads."),
                );
            }
            let hero = &mut self.heroes[h];
            for c in &mut hero.conditions {
                if let Condition::Ringing { tiles } = c {
                    *tiles = tiles.saturating_sub(1);
                }
            }
            hero.conditions
                .retain(|c| !matches!(c, Condition::Ringing { tiles: 0 }));
        }
    }

    pub fn open_scene(&mut self, kind: SceneKind) {
        self.phase = Phase::Scene(Scene {
            kind,
            pos: self.pos,
            notes: vec![],
        });
    }

    pub fn close_scene(&mut self) {
        if matches!(self.phase, Phase::Scene(_)) {
            self.phase = Phase::Exploring;
        }
    }

    /// What the current tile still offers to interact with, if anything.
    pub fn interaction_here(&self) -> Option<SceneKind> {
        match self.dungeon.tile(self.pos).map(|t| &t.encounter)? {
            Encounter::Contact { id, state } if !state.gone => Some(SceneKind::Contact(*id)),
            Encounter::Site { id, state }
                if !state.resolved && self.has_visible_options(Kind::Site, *id) =>
            {
                Some(SceneKind::Site(*id))
            }
            Encounter::Treasure { item: Some(_), .. } => Some(SceneKind::Treasure),
            _ => None,
        }
    }

    pub fn interact(&mut self) {
        if let Some(kind) = self.interaction_here() {
            self.open_scene(kind);
        }
    }

    /// Search the floor of the current tile.
    pub fn search_floor(&mut self) {
        if matches!(self.phase, Phase::Exploring)
            && self.floor.get(&self.pos).is_some_and(|f| !f.is_empty())
        {
            self.open_scene(SceneKind::Loot);
        }
    }

    // ---- Locks, peeking, walls --------------------------------------------------------------

    pub fn unlock_door(&mut self, d: Dir, method: UnlockMethod) {
        if !matches!(
            self.dungeon.tile(self.pos).map(|t| t.exit(d)),
            Some(Exit::Door { locked: true })
        ) {
            return;
        }
        let leader = self.leader_index();
        let opened = match method {
            UnlockMethod::Chit => {
                if self
                    .consume_item(|i| i.kind == ItemKind::AccessChit)
                    .is_none()
                {
                    return;
                }
                if self.rng.die(2) == 1 {
                    self.log(Tone::Info, "The key turns — and snaps in the lock.".into());
                } else {
                    self.log(Tone::Info, "The key turns. You keep it.".into());
                    self.give_item(treasure::chit());
                }
                true
            }
            UnlockMethod::Override => {
                if self
                    .consume_item(|i| i.kind == ItemKind::OverrideKey)
                    .is_none()
                {
                    return;
                }
                self.log(
                    Tone::Info,
                    "The override key cracks the lock and fries itself.".into(),
                );
                true
            }
            UnlockMethod::Bypass => {
                let Some((h, _)) = self.find_item(|i| i.kind == ItemKind::BypassRig) else {
                    return;
                };
                let t = self.test(h, Ability::Focus, BYPASS_DR, "pick the lock");
                if !t.success {
                    self.consume_item(|i| i.kind == ItemKind::BypassRig);
                    self.log(Tone::Bad, "The bypass rig shorts out.".into());
                }
                t.success
            }
            UnlockMethod::Force => {
                let t = self.test(leader, Ability::Brawn, FORCE_DR, "force the door");
                if !t.success {
                    let dmg = self.roll(Dice::d(2));
                    self.hurt_hero(leader, dmg, "the unyielding door");
                }
                t.success
            }
        };
        if opened {
            self.events.push(Event::Unlocked);
            self.dungeon.unlock(self.pos, d);
            if self.living_heroes().is_empty() {
                self.party_wiped();
            } else {
                self.open_door(d);
            }
        }
    }

    pub fn can_peek(&self, method: PeekMethod) -> bool {
        match method {
            PeekMethod::Lens => self
                .find_item(|i| matches!(i.kind, ItemKind::LumenLens { uses } if uses > 0))
                .is_some(),
            PeekMethod::Probe => self.find_item(|i| i.kind == ItemKind::ScoutDrone).is_some(),
            PeekMethod::Scout => self
                .companions
                .iter()
                .any(|c| c.kind == CompanionKind::Drone),
        }
    }

    pub fn peek(&mut self, d: Dir, method: PeekMethod) {
        let from = self.pos;
        let to = from.step(d);
        if !matches!(
            self.dungeon.tile(from).map(|t| t.exit(d)),
            Some(Exit::Door { .. })
        ) || self.dungeon.tile(to).is_some()
        {
            return;
        }
        if !self.can_peek(method) {
            return;
        }
        match method {
            PeekMethod::Lens => {
                if let Some((h, slot)) =
                    self.find_item(|i| matches!(i.kind, ItemKind::LumenLens { .. }))
                {
                    let mut spent = false;
                    if let crate::game::InvSlot::Pack(i) = slot
                        && let ItemKind::LumenLens { uses } = &mut self.heroes[h].pack[i].kind
                    {
                        *uses -= 1;
                        spent = *uses == 0;
                    }
                    if spent {
                        self.take_item(h, slot);
                        self.log(Tone::Info, "The lumen lens burns out.".into());
                    }
                }
            }
            PeekMethod::Probe => {
                self.consume_item(|i| i.kind == ItemKind::ScoutDrone);
            }
            PeekMethod::Scout => {}
        }
        let locked = matches!(
            self.dungeon.tile(from).map(|t| t.exit(d)),
            Some(Exit::Door { locked: true })
        );
        let at = self.reveal(from, d);
        // The door stays closed (and locked) until someone walks through.
        if let Some(t) = self.dungeon.tile_mut(from) {
            t.exits[d.index()] = Exit::Door { locked };
        }
        let seen = self.dungeon.tile_mut(at).map(|t| {
            t.peeked = true;
            describe_encounter(&t.encounter)
        });
        self.log(
            Tone::Good,
            format!(
                "You peer through the {} door: {}.",
                d.name(),
                seen.unwrap_or_default()
            ),
        );
    }

    pub fn break_wall(&mut self, d: Dir) {
        let Some((h, slot)) = self.find_item(|i| {
            matches!(&i.kind, ItemKind::Weapon(w) if matches!(w.special, Some(WeaponSpecial::BreachCharge { charges }) if charges > 0))
        }) else {
            return;
        };
        if !self.dungeon.break_wall(self.pos, d) {
            return;
        }
        if let crate::game::InvSlot::Weapon(i) = slot
            && let ItemKind::Weapon(w) = &mut self.heroes[h].weapons[i].kind
        {
            w.special = Some(WeaponSpecial::BreachCharge { charges: 0 });
        }
        self.events.push(Event::DoorOpened);
        self.log(
            Tone::Good,
            format!(
                "{} breaches the {} wall with a charge!",
                self.heroes[h].name,
                d.name()
            ),
        );
    }

    pub fn cast_light(&mut self, h: usize, idx: usize) {
        let is_light = matches!(self.heroes.get(h).and_then(|x| x.chips.get(idx)).map(|i| &i.kind), Some(ItemKind::Chip(s)) if s.sigil == Sigil::LanternWard);
        if !is_light || !self.heroes[h].alive {
            return;
        }
        if self.run_chip(h, idx) {
            self.flags.lumen_ward = true;
            if let Some(t) = self.dungeon.tile_mut(self.pos) {
                t.warded = true;
            }
            self.events.push(Event::Sigil);
            self.log(Tone::Good, "A shimmering wall of light rises. The next monsters behind a door cannot reach you.".into());
        }
    }

    // ---- Scenes -------------------------------------------------------------------------------

    pub fn scene(&self) -> Option<&Scene> {
        match &self.phase {
            Phase::Scene(s) => Some(s),
            _ => None,
        }
    }

    /// Title and descriptive text for the current scene.
    pub fn scene_text(&self) -> (String, String) {
        let Some(s) = self.scene() else {
            return (String::new(), String::new());
        };
        match s.kind {
            SceneKind::Site(id) => {
                let sc = scenario::get(Kind::Site, id);
                (sc.name.to_string(), sc.desc.to_string())
            }
            SceneKind::Contact(id) => {
                let sc = scenario::get(Kind::Contact, id);
                (format!("{} — {}", sc.name, sc.sub), sc.desc.to_string())
            }
            SceneKind::Treasure => {
                let item = match self.dungeon.tile(s.pos).map(|t| &t.encounter) {
                    Some(Encounter::Treasure { item: Some(i), .. }) => {
                        format!("{} — {}", i.name(), i.summary())
                    }
                    _ => "Nothing remains.".into(),
                };
                (
                    "Treasure".into(),
                    format!("Among the debris something glints: {item}"),
                )
            }
            SceneKind::Loot => (
                "On the floor".into(),
                "Gear lies scattered in the dust.".into(),
            ),
        }
    }

    pub fn scene_choices(&self) -> Vec<Choice> {
        let Some(s) = self.scene() else { return vec![] };
        let mut out = match s.kind {
            SceneKind::Site(id) => self.scenario_choices(Kind::Site, id),
            SceneKind::Contact(id) => self.scenario_choices(Kind::Contact, id),
            SceneKind::Treasure => self.treasure_choices(),
            SceneKind::Loot => self.loot_choices(),
        };
        out.push(Choice::new(0, "Leave", "Return to exploring."));
        out
    }

    pub fn scene_choose(&mut self, code: u16) {
        let Some(s) = self.scene().cloned() else {
            return;
        };
        if code == 0 {
            self.close_scene();
            return;
        }
        match s.kind {
            SceneKind::Site(id) => self.scenario_choose(Kind::Site, id, code),
            SceneKind::Contact(id) => self.scenario_choose(Kind::Contact, id, code),
            SceneKind::Treasure => self.treasure_choose(code),
            SceneKind::Loot => self.loot_choose(code),
        }
    }

    fn treasure_choices(&self) -> Vec<Choice> {
        let item = match self.dungeon.tile(self.pos).map(|t| &t.encounter) {
            Some(Encounter::Treasure { item: Some(i), .. }) => i.clone(),
            _ => return vec![],
        };
        self.heroes
            .iter()
            .enumerate()
            .filter(|(_, h)| h.alive)
            .map(|(i, h)| {
                let room = h.has_room(item.slot()) || item.slot() == crate::items::Slot::Armor;
                let label = if item.slot() == crate::items::Slot::Armor && h.armor.is_some() {
                    format!("{} wears it (drops old armor)", h.name)
                } else {
                    format!("{} takes it", h.name)
                };
                Choice::new(
                    100 + i as u16,
                    label,
                    if room {
                        ""
                    } else {
                        "No room — drop something first."
                    },
                )
                .enabled(room)
            })
            .collect()
    }

    fn treasure_choose(&mut self, code: u16) {
        let h = (code as usize).wrapping_sub(100);
        if !self.heroes.get(h).is_some_and(|x| x.alive) {
            return;
        }
        let item = match self.dungeon.tile_mut(self.pos).map(|t| &mut t.encounter) {
            Some(Encounter::Treasure { item, .. }) => item.take(),
            _ => None,
        };
        let Some(item) = item else { return };
        if item.slot() == crate::items::Slot::Armor
            && let Some(old) = self.heroes[h].armor.take()
        {
            self.floor.entry(self.pos).or_default().push(old);
        }
        let name = item.name();
        match self.heroes[h].store(item) {
            Ok(()) => {
                self.events.push(Event::Loot);
                self.log(
                    Tone::Loot,
                    format!("{} takes the {name}.", self.heroes[h].name),
                );
                if let Some(t) = self.dungeon.tile_mut(self.pos) {
                    t.encounter = Encounter::Cleared;
                }
                self.close_scene();
            }
            Err(back) => {
                if let Some(Encounter::Treasure { item, .. }) =
                    self.dungeon.tile_mut(self.pos).map(|t| &mut t.encounter)
                {
                    *item = Some(back);
                }
            }
        }
    }

    fn loot_choices(&self) -> Vec<Choice> {
        let Some(items) = self.floor.get(&self.pos) else {
            return vec![];
        };
        let leader = self.leader_index();
        items
            .iter()
            .enumerate()
            .map(|(i, it)| {
                let room = self.heroes[leader].has_room(it.slot())
                    || it.slot() == crate::items::Slot::Armor;
                Choice::new(200 + i as u16, format!("Take {}", it.name()), it.summary())
                    .enabled(room)
            })
            .collect()
    }

    fn loot_choose(&mut self, code: u16) {
        let i = (code as usize).wrapping_sub(200);
        let pos = self.pos;
        let Some(item) = self
            .floor
            .get_mut(&pos)
            .and_then(|f| if i < f.len() { Some(f.remove(i)) } else { None })
        else {
            return;
        };
        let leader = self.leader_index();
        if item.slot() == crate::items::Slot::Armor
            && let Some(old) = self.heroes[leader].armor.take()
        {
            self.floor.entry(pos).or_default().push(old);
        }
        let name = item.name();
        match self.heroes[leader].store(item) {
            Ok(()) => self.log(
                Tone::Loot,
                format!("{} picks up {name}.", self.heroes[leader].name),
            ),
            Err(back) => self.floor.entry(pos).or_default().insert(i, back),
        }
        if self.floor.get(&pos).is_none_or(|f| f.is_empty()) {
            self.floor.remove(&pos);
            self.close_scene();
        }
    }
}

pub fn describe_encounter(e: &Encounter) -> String {
    match e {
        Encounter::Cleared | Encounter::Empty => "an empty space".into(),
        Encounter::Site { id, .. } => scenario::get(Kind::Site, *id).name.to_string(),
        Encounter::Treasure { item: Some(i), .. } => format!("a glint of treasure ({})", i.name()),
        Encounter::Treasure { .. } => "picked-over debris".into(),
        Encounter::Contact { id, .. } => {
            format!("a contact — {}", scenario::get(Kind::Contact, *id).name)
        }
        Encounter::Monsters { enemies, .. } => format!(
            "{} hostile creature(s): {}",
            enemies.len(),
            enemies.first().map(|e| e.name.clone()).unwrap_or_default()
        ),
        Encounter::Boss { id, .. } => format!(
            "THE BOSS — {}",
            crate::bestiary::boss(*id).map(|b| b.name).unwrap_or("?")
        ),
    }
}
