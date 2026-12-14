//! Turn-based combat: initiative, attacks, defence, chips, specials, escape and loot.

use crate::bestiary::{self, Special};
use crate::dungeon::Pos;
use crate::game::{Event, Game, Phase, Tone};
use crate::hero::{Companion, CompanionKind, Condition};
use crate::items::{ItemKind, Potion, Reach, Sigil, SigilUse, WeaponSpecial};
use crate::rng::Dice;
use crate::stats::{Ability, DEFAULT_DR};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnemySource {
    Monster(u8),
    Boss(u8),
    Contact(u8),
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Enemy {
    pub uid: u32,
    pub name: String,
    pub source: EnemySource,
    pub hp: i32,
    pub max_hp: i32,
    pub armor: Option<Dice>,
    pub attack: String,
    pub damage: Dice,
    pub special: Special,
    pub half_triggered: bool,
    /// Energy shield points left / maximum (from `Special::EnergyShield`).
    #[serde(default)]
    pub shield: i32,
    #[serde(default)]
    pub shield_max: i32,
    /// Sprite seed for the renderer.
    pub seed: u32,
}

impl Enemy {
    pub fn is_boss(&self) -> bool {
        matches!(self.source, EnemySource::Boss(_))
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    /// The DR heroes must reach to hit this enemy.
    pub fn hit_dr(&self) -> i32 {
        match self.special {
            Special::HardToHit(n) => DEFAULT_DR + n as i32,
            Special::HitDr(n) => n as i32,
            Special::Venting => 11,
            _ => DEFAULT_DR,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Turn {
    Hero(usize),
    /// Combat is over and waiting for the outcome to be acknowledged.
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatResult {
    Victory,
    Escaped,
    Defeat,
}

/// What happens after a victory (beyond loot), e.g. a structure's reward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AfterVictory {
    Nothing,
    /// Resume a site (kind 0) or contact (kind 1) scenario: run its `afters[after]` list.
    Scenario {
        kind: u8,
        id: u8,
        after: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Combat {
    pub enemies: Vec<Enemy>,
    pub pos: Pos,
    pub round: u32,
    pub turn: Turn,
    pub attacks_left: u8,
    pub players_first: bool,
    pub after: AfterVictory,
    /// Scrip earned from enemies killed or put to flight.
    pub loot: u32,
    /// Monster ids slain (for progression and trophies).
    pub slain: Vec<u8>,
    pub boss_slain: Option<u8>,
    pub result: Option<CombatResult>,
    /// Whether this fight came from the tile's own encounter (and should clear it).
    pub tile_encounter: bool,
}

impl Combat {
    pub fn living(&self) -> impl Iterator<Item = (usize, &Enemy)> {
        self.enemies.iter().enumerate().filter(|(_, e)| e.alive())
    }
    pub fn first_living(&self) -> Option<usize> {
        self.living().map(|(i, _)| i).next()
    }
    pub fn has_boss(&self) -> bool {
        self.enemies.iter().any(|e| e.is_boss() && e.alive())
    }
}

/// Player commands available during combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatAction {
    Attack {
        weapon: usize,
        target: usize,
        mighty: bool,
    },
    Cast {
        chip: usize,
        target: usize,
    },
    UseItem {
        item: usize,
    },
    Parley {
        target: usize,
    },
    Escape,
    ToggleLuck,
    /// Acknowledge the end of combat.
    Continue,
}

const MAX_ENEMIES: usize = 12;

// ---- Enemy construction ---------------------------------------------------------------------

impl Game {
    fn next_uid(&mut self) -> u32 {
        self.uid_counter += 1;
        self.uid_counter
    }

    /// Extra HP for deeper expeditions (adaptation A-05) and difficulty.
    fn hp_scaling(&self, boss: bool) -> i32 {
        let depth = self.dungeon.depth.saturating_sub(1) as i32;
        let diff = self.rules.difficulty.enemy_hp_bonus();
        (if boss { depth * 2 } else { depth }) + diff
    }

    pub fn make_monster(&mut self, id: u8) -> Enemy {
        let def = bestiary::monster(id).unwrap_or(&bestiary::MONSTERS[0]);
        let id = if bestiary::monster(id).is_some() {
            id
        } else {
            0
        };
        let hp = (def.hp + self.hp_scaling(false)).max(1);
        let uid = self.next_uid();
        Enemy {
            uid,
            name: def.name.into(),
            source: EnemySource::Monster(id),
            hp,
            max_hp: hp,
            armor: def.armor,
            attack: def.attack.into(),
            damage: def.damage,
            special: def.special,
            half_triggered: false,
            shield: shield_of(def.special),
            shield_max: shield_of(def.special),
            seed: id as u32 * 7919,
        }
    }

    /// A full monster group, rolling the table's quantity die.
    pub fn make_monster_group(&mut self, id: u8) -> Vec<Enemy> {
        let def = bestiary::monster(id).unwrap_or(&bestiary::MONSTERS[0]);
        let n = (self.rng.roll_total(def.quantity).max(1) as usize).min(8);
        // Smaller crews meet smaller packs (v1.1 balance): solo delvers face half, duos three quarters.
        let n = match self.living_heroes().len() {
            0 | 1 => n.div_ceil(2),
            2 => (n * 3).div_ceil(4),
            _ => n,
        }
        .max(1);
        (0..n)
            .map(|i| {
                let mut e = self.make_monster(id);
                if n > 1 {
                    e.name = format!("{} {}", def.name, (b'A' + i as u8) as char);
                }
                e
            })
            .collect()
    }

    pub fn make_boss(&mut self, id: u8) -> Enemy {
        let def = bestiary::boss(id).unwrap_or(&bestiary::BOSSES[0]);
        let id = if bestiary::boss(id).is_some() { id } else { 0 };
        // Bosses are tuned for a crew of three: thin them for smaller crews (v1.1 balance).
        let base = def.hp + self.hp_scaling(true);
        let hp = match self.living_heroes().len() {
            0 | 1 => (base * 11 + 19) / 20 * 1,
            2 => (base * 3 + 3) / 4,
            _ => base,
        }
        .max(1);
        let uid = self.next_uid();
        Enemy {
            uid,
            name: def.name.into(),
            source: EnemySource::Boss(id),
            hp,
            max_hp: hp,
            armor: def.armor,
            attack: def.attack.into(),
            damage: def.damage,
            special: def.special,
            half_triggered: false,
            shield: shield_of(def.special),
            shield_max: shield_of(def.special),
            seed: 100_000 + id as u32,
        }
    }

    pub fn make_custom(
        &mut self,
        name: &str,
        hp: i32,
        armor: Option<Dice>,
        attack: &str,
        damage: Dice,
        source: EnemySource,
    ) -> Enemy {
        let uid = self.next_uid();
        Enemy {
            uid,
            name: name.into(),
            source,
            hp,
            max_hp: hp,
            armor,
            attack: attack.into(),
            damage,
            special: Special::None,
            half_triggered: false,
            shield: 0,
            shield_max: 0,
            seed: name
                .bytes()
                .fold(17u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)),
        }
    }
}

// ---- Combat flow ----------------------------------------------------------------------------

impl Game {
    /// Begin a fight at the party's position.
    pub fn start_combat(&mut self, enemies: Vec<Enemy>, after: AfterVictory, tile_encounter: bool) {
        let pos = self.pos;
        let players_first = self.rng.die(6) >= 4;
        let names = summarize_enemies(&enemies);
        self.log(Tone::Danger, format!("Combat! {names}."));
        self.log(
            Tone::Roll,
            if players_first {
                "Initiative: the party strikes first.".to_string()
            } else {
                "Initiative: the enemy strikes first!".to_string()
            },
        );
        self.events.push(Event::CombatStart);
        self.phase = Phase::Combat(Combat {
            enemies,
            pos,
            round: 1,
            turn: Turn::Hero(0),
            attacks_left: 1,
            players_first,
            after,
            loot: 0,
            slain: vec![],
            boss_slain: None,
            result: None,
            tile_encounter,
        });
        self.on_combat_start();
        if !players_first {
            self.enemy_phase();
            if self.check_combat_end() {
                return;
            }
            self.end_round();
        }
        if !self.check_combat_end() {
            self.begin_hero_turns();
        }
    }

    fn combat(&self) -> Option<&Combat> {
        match &self.phase {
            Phase::Combat(c) => Some(c),
            _ => None,
        }
    }
    fn combat_mut(&mut self) -> Option<&mut Combat> {
        match &mut self.phase {
            Phase::Combat(c) => Some(c),
            _ => None,
        }
    }

    fn on_combat_start(&mut self) {
        // Energy shields come online.
        for h in self.living_heroes() {
            self.heroes[h].shield = self.heroes[h].shield_capacity();
        }
        // Turncoats: 50% chance to turn on the party before each fight.
        let traitors: Vec<usize> = self
            .companions
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == CompanionKind::Turncoat)
            .map(|(i, _)| i)
            .collect();
        for i in traitors.into_iter().rev() {
            if self.rng.die(2) == 1 {
                let c = self.companions.remove(i);
                self.log(Tone::Danger, format!("{} draws on you — betrayal!", c.name));
                let e = self.make_custom(
                    &c.name,
                    c.hp,
                    c.armor,
                    "Sidearm",
                    c.damage.unwrap_or(Dice::d(4)),
                    EnemySource::Other,
                );
                if let Some(cb) = self.combat_mut() {
                    cb.enemies.push(e);
                }
            }
        }
        // Scout drones flee at the sight of monsters.
        let scouts: Vec<String> = self
            .companions
            .iter()
            .filter(|c| c.kind == CompanionKind::Drone)
            .map(|c| c.name.clone())
            .collect();
        if !scouts.is_empty() {
            self.companions.retain(|c| c.kind != CompanionKind::Drone);
            for s in scouts {
                self.log(
                    Tone::Bad,
                    format!("{s} powers down and drops out of the fight."),
                );
            }
        }
        // A lattice echo drifts in.
        if self.flags.echo_pending {
            self.flags.echo_pending = false;
            if self.rng.die(6) <= 3 {
                self.log(
                    Tone::Danger,
                    "A lattice echo flickers into being — and it is hostile!".into(),
                );
                let g = self.make_custom(
                    "Lattice Echo",
                    3,
                    Some(Dice::d(6)),
                    "Phase lash",
                    Dice::d(6),
                    EnemySource::Other,
                );
                if let Some(cb) = self.combat_mut() {
                    cb.enemies.push(g);
                }
            } else {
                self.log(
                    Tone::Good,
                    "A lattice echo flickers into being and takes your side.".into(),
                );
                let seed = self.rng.next_u32();
                let mut g = Companion::fighter(
                    "Lattice Echo",
                    3,
                    Dice::d(6),
                    Some(Dice::d(6)),
                    CompanionKind::Fighter,
                    seed,
                );
                g.fights_left = Some(1);
                self.companions.push(g);
            }
        }
        // On-sight specials.
        let specials: Vec<Special> = self
            .combat()
            .map(|c| c.enemies.iter().map(|e| e.special).collect())
            .unwrap_or_default();
        if specials.contains(&Special::Glitch) {
            for h in self.living_heroes() {
                let t = self.test(h, Ability::Focus, DEFAULT_DR, "resist the visual glitch");
                if !t.success {
                    self.heroes[h].add_condition(Condition::Glitched);
                    self.log(
                        Tone::Bad,
                        format!("{} reels, dizzy (−1 to hit).", self.heroes[h].name),
                    );
                }
            }
        }
        if specials.contains(&Special::Shriek) {
            self.log(Tone::Danger, "An ear-splitting SHRIEK of feedback!".into());
            for h in self.living_heroes() {
                let t = self.test(h, Ability::Grit, DEFAULT_DR, "resist the shriek");
                if !t.success {
                    let tiles = self.rng.die(10) as u8;
                    self.heroes[h].add_condition(Condition::Ringing { tiles });
                    self.log(
                        Tone::Bad,
                        format!(
                            "{} has ringing ears for {tiles} chambers.",
                            self.heroes[h].name
                        ),
                    );
                }
            }
        }
    }

    pub fn living_heroes(&self) -> Vec<usize> {
        self.heroes
            .iter()
            .enumerate()
            .filter(|(_, h)| h.alive)
            .map(|(i, _)| i)
            .collect()
    }

    fn begin_hero_turns(&mut self) {
        self.advance_to_hero(0);
    }

    /// Find the next hero from `start` who can act; resolve skipped turns. If none, run the
    /// rest of the round.
    fn advance_to_hero(&mut self, start: usize) {
        let mut idx = start;
        loop {
            if self.check_combat_end() {
                return;
            }
            if idx >= self.heroes.len() {
                self.companion_phase();
                if self.check_combat_end() {
                    return;
                }
                self.enemy_phase();
                if self.check_combat_end() {
                    return;
                }
                self.end_round();
                if self.check_combat_end() {
                    return;
                }
                idx = 0;
                continue;
            }
            if !self.heroes[idx].alive {
                idx += 1;
                continue;
            }
            if self.heroes[idx].remove_condition(|c| matches!(c, Condition::Stunned)) {
                self.log(
                    Tone::Bad,
                    format!("{} is stunned and loses the turn.", self.heroes[idx].name),
                );
                idx += 1;
                continue;
            }
            // Hush venom bites at the start of the turn until shaken off.
            if self.heroes[idx].has(Condition::HushVenom) {
                let t = self.test(idx, Ability::Grit, DEFAULT_DR, "shake off the venom");
                if t.success {
                    self.heroes[idx].remove_condition(|c| matches!(c, Condition::HushVenom));
                    self.log(
                        Tone::Good,
                        format!("{} purges the venom.", self.heroes[idx].name),
                    );
                } else {
                    let d = self.rng.roll_total(Dice::d(4));
                    self.hurt_hero(idx, d, "venom");
                    if !self.heroes[idx].alive {
                        idx += 1;
                        continue;
                    }
                }
            }
            let rage = self.heroes[idx].has_kind(|c| matches!(c, Condition::Surge { .. }));
            if let Some(c) = self.combat_mut() {
                c.turn = Turn::Hero(idx);
                c.attacks_left = if rage { 2 } else { 1 };
            }
            return;
        }
    }

    fn end_hero_turn(&mut self) {
        let Some(Turn::Hero(h)) = self.combat().map(|c| c.turn) else {
            return;
        };
        self.heroes[h].remove_condition(|c| matches!(c, Condition::Entangled));
        self.advance_to_hero(h + 1);
    }

    /// Returns true (and finalises) when the fight is over.
    fn check_combat_end(&mut self) -> bool {
        let Some(c) = self.combat() else { return true };
        if c.result.is_some() {
            return true;
        }
        if self.heroes.iter().all(|h| !h.alive) {
            self.finish_combat(CombatResult::Defeat);
            return true;
        }
        if c.living().next().is_none() {
            self.finish_combat(CombatResult::Victory);
            return true;
        }
        false
    }

    fn finish_combat(&mut self, result: CombatResult) {
        let pos = self.pos;
        // Clear fight-only conditions and one-fight buffs.
        for h in &mut self.heroes {
            h.conditions.retain(|c| {
                !c.combat_only() && !matches!(c, Condition::Primed { .. } | Condition::Jammed)
            });
        }
        // Companions that only stay for a number of fights.
        let mut leaving = vec![];
        for c in &mut self.companions {
            if let Some(n) = c.fights_left.as_mut() {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    leaving.push(c.name.clone());
                }
            }
        }
        self.companions
            .retain(|c| c.hp > 0 && c.fights_left != Some(0));
        for n in leaving {
            self.log(Tone::Info, format!("{n} departs."));
        }
        let Some(c) = self.combat_mut() else { return };
        c.result = Some(result);
        c.turn = Turn::Over;
        let survivors: Vec<Enemy> = c.enemies.iter().filter(|e| e.alive()).cloned().collect();
        let loot = c.loot;
        let tile_encounter = c.tile_encounter;
        match result {
            CombatResult::Victory => {
                self.scrip += loot;
                self.events.push(Event::Victory);
                self.log(
                    Tone::Loot,
                    format!("Victory! The party loots {loot} scrip."),
                );
                if tile_encounter && let Some(t) = self.dungeon.tile_mut(pos) {
                    t.encounter = crate::encounter::Encounter::Cleared;
                }
                // Catching your breath: survivors recover a little after every won fight, so a
                // careful crew is never left with no way to recover but consumables.
                let breather = if self.rules.difficulty == crate::game::Difficulty::Rookie {
                    2
                } else {
                    1
                };
                let mut healed = false;
                for h in self
                    .heroes
                    .iter_mut()
                    .filter(|h| h.alive && h.hp < h.max_hp)
                {
                    healed |= h.heal(breather) > 0;
                }
                if healed {
                    self.log(Tone::Info, "The crew catches its breath.".into());
                }
            }
            CombatResult::Escaped => {
                if loot > 0 {
                    self.scrip += loot;
                    self.log(
                        Tone::Loot,
                        format!("You grabbed {loot} scrip from the fallen while fleeing."),
                    );
                }
                // Survivors stay in the tile, wounds and all.
                if tile_encounter && let Some(t) = self.dungeon.tile_mut(pos) {
                    match &mut t.encounter {
                        crate::encounter::Encounter::Monsters { enemies, .. }
                        | crate::encounter::Encounter::Boss { enemies, .. } => *enemies = survivors,
                        _ => {}
                    }
                }
            }
            CombatResult::Defeat => {
                self.events.push(Event::Defeat);
                self.log(
                    Tone::Danger,
                    "The party has fallen. Gloamgrid claims more bones.".into(),
                );
            }
        }
    }

    /// Process the "Continue" after combat ends.
    fn conclude_combat(&mut self) {
        let Some(c) = self.combat().cloned() else {
            return;
        };
        match c.result {
            Some(CombatResult::Defeat) => self.party_wiped(),
            Some(CombatResult::Escaped) => {
                self.phase = Phase::Exploring;
                self.retreat();
            }
            Some(CombatResult::Victory) => {
                self.phase = Phase::Exploring;
                for id in &c.slain {
                    self.record_kill(*id);
                }
                if let Some(b) = c.boss_slain {
                    self.boss_defeated(b);
                } else {
                    // Level-up takes precedence; the site/contact can be revisited via Interact.
                    self.check_level_up();
                    if matches!(self.phase, Phase::Exploring) {
                        match c.after {
                            AfterVictory::Scenario { kind, id, after } => {
                                let k = if kind == 0 {
                                    crate::scenario::Kind::Site
                                } else {
                                    crate::scenario::Kind::Contact
                                };
                                self.resume_scenario(k, id, after)
                            }
                            AfterVictory::Nothing => {}
                        }
                    }
                }
            }
            None => {}
        }
    }

    // ---- Player actions -------------------------------------------------------------------

    pub fn combat_action(&mut self, action: CombatAction) {
        let Some(c) = self.combat() else { return };
        if action == CombatAction::Continue {
            if c.result.is_some() {
                self.conclude_combat();
            }
            return;
        }
        let Turn::Hero(h) = c.turn else { return };
        match action {
            CombatAction::ToggleLuck => {
                let hero = &mut self.heroes[h];
                if hero.luck > 0 {
                    hero.luck_armed = !hero.luck_armed;
                }
            }
            CombatAction::Attack {
                weapon,
                target,
                mighty,
            } => {
                if self.heroes[h].has(Condition::Entangled) {
                    self.log(
                        Tone::Bad,
                        format!("{} is restrained and cannot attack!", self.heroes[h].name),
                    );
                    self.end_hero_turn();
                    return;
                }
                self.hero_attack(h, weapon, target, mighty);
                if self.check_combat_end() {
                    return;
                }
                let left = self.combat_mut().map(|c| {
                    c.attacks_left = c.attacks_left.saturating_sub(1);
                    c.attacks_left
                });
                if left == Some(0) || !self.heroes[h].alive {
                    self.end_hero_turn();
                }
            }
            CombatAction::Cast { chip, target } => {
                if self.cast_in_combat(h, chip, target) && !self.check_combat_end() {
                    self.end_hero_turn();
                }
            }
            CombatAction::UseItem { item } => {
                if self.use_pack_item(h, item, true) && !self.check_combat_end() {
                    self.end_hero_turn();
                }
            }
            CombatAction::Parley { target } => {
                self.parley(h, target);
                if !self.check_combat_end() {
                    self.end_hero_turn();
                }
            }
            CombatAction::Escape => self.escape(h),
            CombatAction::Continue => {}
        }
    }

    fn target_or_first(&self, target: usize) -> Option<usize> {
        let c = self.combat()?;
        if c.enemies.get(target).is_some_and(|e| e.alive()) {
            Some(target)
        } else {
            c.first_living()
        }
    }

    fn hero_attack(&mut self, h: usize, weapon: usize, target: usize, mighty: bool) {
        let Some(t) = self.target_or_first(target) else {
            return;
        };
        let Some(w) = self.heroes[h].weapon(weapon).cloned() else {
            return;
        };
        let enemy = self
            .combat()
            .map(|c| c.enemies[t].clone())
            .expect("in combat");
        let ability = w.attack_ability();
        let modifier = w.hit_bonus as i32 + self.to_hit_bonus(h, &enemy);
        let verb = if w.reach == Reach::Melee {
            "swings"
        } else {
            "shoots"
        };
        let test = self.test_mod(
            h,
            ability,
            modifier,
            enemy.hit_dr(),
            &format!("{verb} {} at {}", w.name, enemy.name),
        );
        if !test.success {
            self.events.push(Event::Miss { enemy: enemy.uid });
            return;
        }
        let mighty = mighty && self.heroes[h].luck > 0;
        let mut dmg = if mighty {
            self.heroes[h].luck -= 1;
            self.log(
                Tone::Good,
                format!("{} spends Luck for a mighty blow!", self.heroes[h].name),
            );
            w.damage.max()
        } else {
            let r = self.rng.roll(w.damage, self.rules.exploding_dice);
            r.total
        };
        dmg += self.heroes[h].damage_bonus();
        if test.critical() && self.rules.critical_hits {
            dmg *= 2;
            self.log(Tone::Good, "Critical hit! Damage doubled.".into());
        }
        let ignore_armor =
            w.special == Some(WeaponSpecial::PhaseEdge) && enemy.special == Special::Phased;
        self.damage_enemy(t, dmg, !ignore_armor, Some(h), &w.name);
    }

    /// Situational to-hit bonuses shared by weapon attacks.
    fn to_hit_bonus(&self, h: usize, enemy: &Enemy) -> i32 {
        let mut m = 0;
        if self.heroes[h].has_implant(crate::items::Implant::TargetingEye)
            && self.heroes[h]
                .weapons
                .iter()
                .any(|w| matches!(&w.kind, ItemKind::Weapon(x) if x.reach == Reach::Ranged))
        {
            m += 1;
        }
        if self
            .companions
            .iter()
            .any(|c| c.kind == CompanionKind::Beacon && c.hp > 0)
        {
            m += 2;
        }
        if !enemy.is_boss() && self.heroes[h].has_pack(|k| matches!(k, ItemKind::ThreatCodex)) {
            m += 1;
        }
        if self.heroes[h].has(Condition::Glitched) {
            m -= 1;
        }
        m
    }

    /// Apply damage to an enemy, with armor, specials and death handling.
    pub fn damage_enemy(
        &mut self,
        t: usize,
        raw: i32,
        use_armor: bool,
        attacker: Option<usize>,
        source: &str,
    ) {
        let Some(enemy) = self.combat().and_then(|c| c.enemies.get(t).cloned()) else {
            return;
        };
        // Energy shields soak damage first (not chips: those ignore armor, not shields).
        let mut raw = raw;
        if enemy.shield > 0 {
            let soaked = enemy.shield.min(raw);
            if let Some(cb) = self.combat_mut() {
                cb.enemies[t].shield -= soaked;
            }
            raw -= soaked;
            self.log(
                Tone::Info,
                format!("{}'s shield absorbs {soaked}.", enemy.name),
            );
            if raw <= 0 {
                return;
            }
        }
        let reduction = if use_armor {
            self.armor_roll(enemy.armor)
        } else {
            0
        };
        let dealt = (raw - reduction).max(1);
        let armor_txt = if reduction > 0 {
            format!(" ({raw} − {reduction} armor)")
        } else {
            String::new()
        };
        self.log(
            Tone::Good,
            format!("{source} hits {} for {dealt}{armor_txt}.", enemy.name),
        );
        self.events.push(Event::EnemyHurt {
            enemy: enemy.uid,
            amount: dealt,
        });
        if let Some(h) = attacker
            && self.heroes[h].has(Condition::Leech)
        {
            let healed = self.heroes[h].heal(dealt);
            if healed > 0 {
                self.log(
                    Tone::Good,
                    format!("{} drinks {healed} HP of stolen life.", self.heroes[h].name),
                );
            }
        }
        let (new_hp, max_hp, half_was) = {
            let c = self.combat_mut().expect("in combat");
            let e = &mut c.enemies[t];
            e.hp -= dealt;
            (e.hp, e.max_hp, e.half_triggered)
        };
        // Wound reactions.
        match enemy.special {
            Special::CoolantSplash => {
                let n = self.rng.die(4);
                self.log(
                    Tone::Danger,
                    format!("{n} acid bubbles burst from the wound!"),
                );
                if let Some(h) = attacker {
                    for _ in 0..n {
                        if !self.heroes[h].alive {
                            break;
                        }
                        let tt = self.test(h, Ability::Reflex, DEFAULT_DR, "dodge an acid bubble");
                        if !tt.success {
                            let d = self.rng.roll_total(Dice::d(4));
                            self.hurt_hero(h, d, "acid");
                        }
                    }
                }
            }
            Special::Venting => {
                if let Some(h) = attacker {
                    let tt = self.test(h, Ability::Reflex, DEFAULT_DR, "avoid the bile spray");
                    if !tt.success {
                        let d = self.rng.roll_total(Dice::d(6));
                        self.hurt_hero(h, d, "bile");
                    }
                }
            }
            _ => {}
        }
        // Half-HP triggers.
        if new_hp > 0 && !half_was && new_hp * 2 <= max_hp {
            if let Some(c) = self.combat_mut() {
                c.enemies[t].half_triggered = true;
            }
            self.half_hp_trigger(t, &enemy);
        }
        if new_hp <= 0 {
            self.enemy_dies(t);
        }
    }

    fn half_hp_trigger(&mut self, t: usize, enemy: &Enemy) {
        match enemy.special {
            Special::CallBackup => {
                let n = self.rng.die(6) as usize;
                self.log(
                    Tone::Danger,
                    format!("{} calls for backup: {n} more units drop in!", enemy.name),
                );
                let mut new = vec![];
                for _ in 0..n {
                    new.push(self.make_monster(bestiary::BACKUP_MONSTER));
                }
                self.add_enemies(new);
            }
            Special::Hexcast => {
                let n = self.rng.die(4) as usize;
                self.log(
                    Tone::Danger,
                    format!(
                        "{} tears the air open: {n} hex-drones spiral out!",
                        enemy.name
                    ),
                );
                let mut new = vec![];
                for i in 0..n {
                    let mut d = self.make_custom(
                        "Hex-drone",
                        2,
                        None,
                        "Lance",
                        Dice::d(6),
                        EnemySource::Other,
                    );
                    d.name = format!("Hex-drone {}", (b'A' + i as u8) as char);
                    new.push(d);
                }
                self.add_enemies(new);
            }
            Special::Harden => {
                if let Some(c) = self.combat_mut() {
                    c.enemies[t].armor = Some(Dice::d(8));
                }
                self.log(
                    Tone::Bad,
                    format!("{} hardens its plating (armor d8)!", enemy.name),
                );
            }
            _ => {}
        }
    }

    pub fn add_enemies(&mut self, new: Vec<Enemy>) {
        if let Some(c) = self.combat_mut() {
            let room = MAX_ENEMIES.saturating_sub(c.living().count());
            c.enemies.extend(new.into_iter().take(room));
        }
    }

    fn enemy_dies(&mut self, t: usize) {
        let Some(enemy) = self.combat().map(|c| c.enemies[t].clone()) else {
            return;
        };
        match enemy.special {
            Special::Reboot if self.rng.die(6) == 1 => {
                if let Some(c) = self.combat_mut() {
                    c.enemies[t].hp = c.enemies[t].max_hp;
                }
                self.log(
                    Tone::Danger,
                    format!("{} reboots with a shriek of static!", enemy.name),
                );
                return;
            }
            Special::LastStrike => {
                self.log(
                    Tone::Danger,
                    format!("{} lashes out with its last charge!", enemy.name),
                );
                self.enemy_attack_random(&enemy);
            }
            Special::Overload if self.rng.die(4) == 1 => {
                self.log(
                    Tone::Danger,
                    format!("{} OVERLOADS in a burst of shrapnel!", enemy.name),
                );
                for h in self.living_heroes() {
                    let d = self.rng.roll_total(Dice::d(6));
                    self.hurt_hero(h, d, "the overload");
                }
            }
            _ => {}
        }
        self.log(Tone::Good, format!("{} is slain.", enemy.name));
        self.events.push(Event::EnemyDied { enemy: enemy.uid });
        if let Some(c) = self.combat_mut() {
            c.loot += enemy.max_hp.max(0) as u32;
            match enemy.source {
                EnemySource::Monster(id) => c.slain.push(id),
                EnemySource::Boss(id) => c.boss_slain = Some(id),
                _ => {}
            }
        }
        for h in self.heroes.iter_mut().filter(|h| h.alive) {
            h.kills += 1;
        }
        if let EnemySource::Contact(id) = enemy.source {
            self.contact_killed(id);
        }
    }

    /// Remove an enemy from the fight without killing it. `loot` grants its HP in scrip.
    pub fn enemy_leaves(&mut self, t: usize, loot: bool) {
        if let Some(c) = self.combat_mut() {
            let e = &mut c.enemies[t];
            let value = e.max_hp.max(0) as u32;
            e.hp = 0;
            if loot {
                c.loot += value;
            }
        }
    }

    fn cast_in_combat(&mut self, h: usize, idx: usize, target: usize) -> bool {
        let Some(item) = self.heroes[h].chips.get(idx).cloned() else {
            return false;
        };
        let ItemKind::Chip(chip) = item.kind else {
            return false;
        };
        if chip.sigil.usage() != SigilUse::Combat {
            self.log(
                Tone::Info,
                format!("{} cannot be used in combat.", chip.sigil.name()),
            );
            return false;
        }
        if self.heroes[h].has(Condition::Jammed) {
            self.log(
                Tone::Bad,
                format!("{} has no voice to read chips!", self.heroes[h].name),
            );
            return false;
        }
        let t = self.target_or_first(target);
        let target_enemy = t.and_then(|t| self.combat().map(|c| c.enemies[t].clone()));
        if matches!(
            chip.sigil,
            Sigil::DreadStatic | Sigil::Dislocate | Sigil::Overwrite | Sigil::PocketVoid
        ) && target_enemy.as_ref().is_some_and(|e| e.is_boss())
        {
            self.log(Tone::Info, "Bosses are immune to that chip.".into());
            return false;
        }
        if !self.run_chip(h, idx) {
            return true; // turn spent on the failed reading
        }
        self.events.push(Event::Sigil);
        let sigil = chip.sigil;
        match sigil {
            Sigil::ArcLash | Sigil::Fluxspike | Sigil::NullLance | Sigil::SolarSear => {
                if let Some(t) = t {
                    let dmg = self
                        .rng
                        .roll(
                            sigil.damage().unwrap_or(Dice::d(6)),
                            self.rules.exploding_dice,
                        )
                        .total;
                    self.damage_enemy(t, dmg, false, Some(h), sigil.name());
                }
            }
            Sigil::SwarmScript => {
                let targets: Vec<usize> = self
                    .combat()
                    .map(|c| c.living().map(|(i, _)| i).take(4).collect())
                    .unwrap_or_default();
                for t in targets {
                    let dmg = self.rng.roll(Dice::d(6), self.rules.exploding_dice).total;
                    self.damage_enemy(t, dmg, false, Some(h), "The grubswarm");
                }
            }
            Sigil::DreadStatic => {
                if let (Some(t), Some(e)) = (t, target_enemy) {
                    self.log(
                        Tone::Good,
                        format!("{} flees in terror from the fog!", e.name),
                    );
                    self.enemy_leaves(t, true);
                }
            }
            Sigil::Dislocate => {
                if let (Some(t), Some(e)) = (t, target_enemy) {
                    self.enemy_leaves(t, false);
                    self.banish_to_random_room(e);
                }
            }
            Sigil::Overwrite => {
                if let (Some(t), Some(e)) = (t, target_enemy) {
                    self.log(Tone::Good, format!("{} turns and joins your side!", e.name));
                    self.enemy_leaves(t, false);
                    let mut c = Companion::fighter(
                        &e.name,
                        e.hp.max(1),
                        e.damage,
                        e.armor,
                        CompanionKind::Construct,
                        e.seed,
                    );
                    c.max_hp = e.max_hp;
                    c.fights_left = Some(2);
                    self.companions.push(c);
                }
            }
            Sigil::ConjureConstruct => self.summon_ally(1),
            Sigil::PocketVoid => {
                if let (Some(t), Some(e)) = (t, target_enemy) {
                    self.log(
                        Tone::Good,
                        format!("Your jaw unhinges and swallows {} whole!", e.name),
                    );
                    if let Some(c) = self.combat_mut() {
                        c.enemies[t].hp = 0;
                    }
                    self.enemy_dies(t);
                }
            }
            Sigil::LanternWard | Sigil::GlamourMask => {}
        }
        true
    }

    /// Summon a random monster as a temporary ally.
    pub fn summon_ally(&mut self, fights: u8) {
        let id = self.random_monster_id();
        let e = self.make_monster(id);
        self.log(
            Tone::Good,
            format!("A {} answers the summons and fights for you!", e.name),
        );
        let mut c = Companion::fighter(
            &e.name,
            e.hp,
            e.damage,
            e.armor,
            CompanionKind::Construct,
            e.seed,
        );
        c.fights_left = Some(fights);
        self.companions.push(c);
    }

    pub fn random_monster_id(&mut self) -> u8 {
        let depth = self.dungeon.depth;
        bestiary::random_monster(&mut self.rng, depth)
    }

    fn parley(&mut self, h: usize, target: usize) {
        let Some(t) = self.target_or_first(target) else {
            return;
        };
        let Some(e) = self.combat().map(|c| c.enemies[t].clone()) else {
            return;
        };
        if e.special != Special::Negotiable {
            return;
        }
        let test = self.test(
            h,
            Ability::Focus,
            DEFAULT_DR,
            &format!("reason with {}", e.name),
        );
        if test.success {
            self.log(
                Tone::Good,
                format!(
                    "{} listens, considers, and politely leaves — dropping a purse.",
                    e.name
                ),
            );
            self.enemy_leaves(t, true);
        } else {
            self.log(Tone::Bad, format!("{} is not amused.", e.name));
        }
    }

    fn escape(&mut self, h: usize) {
        let free = self.combat().is_some_and(|c| {
            c.enemies
                .iter()
                .any(|e| e.alive() && e.special == Special::Phased)
        });
        let boots = self.heroes[h].take_pack(|k| matches!(k, ItemKind::PhaseSoles));
        if free {
            self.log(
                Tone::Info,
                "The phased thing does not pursue. You simply walk away.".into(),
            );
        } else if boots.is_some() {
            self.log(
                Tone::Good,
                format!(
                    "{}'s phase soles carry the party out silently.",
                    self.heroes[h].name
                ),
            );
        } else {
            // Rulebook: escape always succeeds; a failed Reflex test means one parting attack.
            for hero in self.living_heroes() {
                let t = self.test(hero, Ability::Reflex, DEFAULT_DR, "escape");
                if !t.success {
                    let attacker = self
                        .combat()
                        .and_then(|c| c.living().map(|(_, e)| e.clone()).next());
                    if let Some(e) = attacker {
                        self.enemy_attack_hero(&e, hero, false);
                    }
                }
            }
        }
        if self.heroes.iter().all(|h| !h.alive) {
            self.check_combat_end();
            return;
        }
        self.log(Tone::Info, "The party escapes!".into());
        self.finish_combat(CombatResult::Escaped);
    }

    // ---- Allies and enemies ---------------------------------------------------------------

    fn companion_phase(&mut self) {
        let fighters: Vec<usize> = self
            .companions
            .iter()
            .enumerate()
            .filter(|(_, c)| c.can_fight())
            .map(|(i, _)| i)
            .collect();
        for ci in fighters {
            let Some(t) = self.pick_living_enemy() else {
                return;
            };
            let comp = self.companions[ci].clone();
            let enemy = self.combat().map(|c| c.enemies[t].clone()).expect("combat");
            let roll = self.rng.die(20) as i32;
            if roll >= enemy.hit_dr() || roll == 20 {
                let dmg = self
                    .rng
                    .roll(comp.damage.unwrap_or(Dice::d(4)), self.rules.exploding_dice)
                    .total;
                self.damage_enemy(t, dmg, true, None, &comp.name);
            } else {
                self.log(Tone::Info, format!("{} misses {}.", comp.name, enemy.name));
            }
            if self.combat().is_some_and(|c| c.living().next().is_none()) {
                return;
            }
        }
    }

    fn pick_living_enemy(&mut self) -> Option<usize> {
        let living: Vec<usize> = self.combat()?.living().map(|(i, _)| i).collect();
        self.rng.pick(&living).copied()
    }

    fn enemy_phase(&mut self) {
        let attackers: Vec<usize> = self
            .combat()
            .map(|c| c.living().map(|(i, _)| i).collect())
            .unwrap_or_default();
        let round = self.combat().map(|c| c.round).unwrap_or(1);
        // Ritualists: one ritual attempt per group every second round.
        let ritual = self
            .combat()
            .is_some_and(|c| c.living().any(|(_, e)| e.special == Special::Ritual));
        if ritual && round.is_multiple_of(2) {
            if self.rng.die(6) >= 4 {
                let id = self.random_monster_id();
                let summoned = self.make_monster(id);
                self.log(
                    Tone::Danger,
                    format!("The ritual completes — a {} answers!", summoned.name),
                );
                self.add_enemies(vec![summoned]);
            } else {
                self.log(Tone::Info, "The ritual sputters… nothing answers.".into());
            }
        }
        for i in attackers {
            let Some(e) = self.combat().and_then(|c| c.enemies.get(i).cloned()) else {
                continue;
            };
            if !e.alive() || self.heroes.iter().all(|h| !h.alive) {
                continue;
            }
            match e.special {
                Special::Sweep => {
                    self.log(Tone::Danger, format!("{} swings its chain-flail!", e.name));
                    let targets = self.living_heroes();
                    let mut count = 0;
                    for h in targets.into_iter().take(4) {
                        self.enemy_attack_hero(&e, h, true);
                        count += 1;
                    }
                    let comps: Vec<usize> = (0..self.companions.len()).take(4 - count).collect();
                    for ci in comps.into_iter().rev() {
                        self.enemy_attack_companion(&e, ci);
                    }
                }
                Special::Beamsweep if round.is_multiple_of(2) => {
                    let Some(h) = self.random_hero() else {
                        continue;
                    };
                    self.log(
                        Tone::Danger,
                        format!("Blue flames pour from {}'s eye sockets!", e.name),
                    );
                    let mut flame = e.clone();
                    flame.damage = Dice::nd(2, 6);
                    flame.attack = "Eye-flames".into();
                    flame.special = Special::Beamsweep;
                    self.enemy_attack_hero(&flame, h, true);
                }
                _ => self.enemy_attack_random(&e),
            }
            if self.heroes.iter().all(|h| !h.alive) {
                return;
            }
        }
    }

    fn random_hero(&mut self) -> Option<usize> {
        let l = self.living_heroes();
        self.rng.pick(&l).copied()
    }

    /// An enemy attacks a random living hero or fighting companion.
    fn enemy_attack_random(&mut self, e: &Enemy) {
        let heroes = self.living_heroes();
        let comps: Vec<usize> = self
            .companions
            .iter()
            .enumerate()
            .filter(|(_, c)| c.hp > 0)
            .map(|(i, _)| i)
            .collect();
        let total = heroes.len() + comps.len();
        if total == 0 {
            return;
        }
        let pick = self.rng.index(total);
        if pick < heroes.len() {
            self.enemy_attack_hero(e, heroes[pick], true);
        } else {
            self.enemy_attack_companion(e, comps[pick - heroes.len()]);
        }
    }

    fn enemy_attack_companion(&mut self, e: &Enemy, ci: usize) {
        let Some(c) = self.companions.get(ci).cloned() else {
            return;
        };
        // Companions defend on a flat d20 ≥ 12.
        if self.rng.die(20) as i32 >= DEFAULT_DR {
            self.log(
                Tone::Info,
                format!("{} dodges {}'s {}.", c.name, e.name, e.attack),
            );
            return;
        }
        let raw = self.rng.roll(e.damage, self.rules.exploding_dice).total;
        let dmg = (raw - self.armor_roll(c.armor)).max(1);
        self.companions[ci].hp -= dmg;
        self.log(Tone::Bad, format!("{} hits {} for {dmg}.", e.name, c.name));
        if e.special == Special::Siphon {
            self.enemy_heal(e.uid, dmg);
        }
        if self.companions[ci].hp <= 0 {
            let dead = self.companions.remove(ci);
            self.log(Tone::Danger, format!("{} is killed!", dead.name));
            if dead.kind == CompanionKind::Client {
                self.flags.client_lost = true;
            }
        }
    }

    fn enemy_heal(&mut self, uid: u32, amount: i32) {
        if let Some(c) = self.combat_mut()
            && let Some(e) = c.enemies.iter_mut().find(|e| e.uid == uid)
        {
            e.hp += amount;
        }
        self.log(
            Tone::Danger,
            format!("The Hush siphons {amount} HP back into its host!"),
        );
    }

    /// Resolve one enemy attack against a hero, including the defence test and on-hit effects.
    pub fn enemy_attack_hero(&mut self, e: &Enemy, h: usize, allow_followup: bool) {
        if !self.heroes[h].alive {
            return;
        }
        let (ability, mut dr) = match e.special {
            Special::DefendWithFocus => (Ability::Focus, DEFAULT_DR),
            Special::Hexcast => (Ability::Grit, DEFAULT_DR),
            _ => (Ability::Reflex, DEFAULT_DR),
        };
        if e.special == Special::WeakPoint {
            dr += 1;
        }
        let mut modifier = 0;
        if e.special == Special::Sensorless {
            modifier += 2;
        }
        if self.heroes[h].has_kind(|c| matches!(c, Condition::Ringing { .. })) {
            modifier -= 1;
        }
        let name = self.heroes[h].name.clone();
        let t = self.test_mod(
            h,
            ability,
            modifier,
            dr,
            &format!("defend against {}'s {}", e.name, e.attack),
        );
        if t.success {
            self.events.push(Event::HeroDodged { hero: h });
            return;
        }
        let exploding = self.rules.exploding_dice || e.special == Special::Frenzy;
        let roll = self.rng.roll(e.damage, exploding);
        let maxed = roll
            .faces
            .first()
            .is_some_and(|f| *f as i32 == e.damage.sides as i32);
        let reduction = self.armor_roll(self.heroes[h].armor_dice());
        let plate = self.heroes[h].has_implant(crate::items::Implant::DermalPlate) as i32;
        let dmg = (roll.total - reduction - plate).max(1);
        let armor_txt = if reduction + plate > 0 {
            format!(" ({} − {} armor)", roll.total, reduction + plate)
        } else {
            String::new()
        };
        self.log(
            Tone::Bad,
            format!(
                "{}'s {} hits {name} for {dmg}{armor_txt}.",
                e.name, e.attack
            ),
        );
        self.hurt_hero(h, dmg, &e.name);
        if e.special == Special::Siphon {
            self.enemy_heal(e.uid, dmg);
        }
        if !self.heroes[h].alive {
            return;
        }
        self.on_hit_effects(e, h, maxed, allow_followup);
    }

    fn on_hit_effects(&mut self, e: &Enemy, h: usize, maxed: bool, allow_followup: bool) {
        let name = self.heroes[h].name.clone();
        match e.special {
            Special::Toxin => {
                if !self
                    .test(h, Ability::Grit, DEFAULT_DR, "resist the toxin")
                    .success
                {
                    self.heroes[h].add_condition(Condition::Toxin);
                    self.log(Tone::Bad, format!("{name} is dosed with toxin!"));
                }
            }
            Special::Entangle => {
                self.heroes[h].add_condition(Condition::Entangled);
                self.log(Tone::Bad, format!("{name} is caught in the cable snarl!"));
            }
            Special::Contagion => {
                if self.rng.die(6) == 1 {
                    self.heroes[h].add_condition(Condition::Contaminated);
                    let d = self.rng.roll_total(Dice::d(4));
                    self.log(Tone::Bad, format!("The bite festers — {name} is infected!"));
                    self.hurt_hero(h, d, "infection");
                }
            }
            Special::StaticHit => {
                if self.rng.die(6) == 1 && !self.heroes[h].has(Condition::Static) {
                    self.heroes[h].add_condition(Condition::Static);
                    self.log(
                        Tone::Bad,
                        format!("Black spores take root in {name} (−1 Focus)."),
                    );
                }
            }
            Special::Rend => {
                if !self
                    .test(h, Ability::Grit, DEFAULT_DR, "tear free of the jaws")
                    .success
                {
                    let d = self.rng.roll_total(Dice::d(4));
                    self.hurt_hero(h, d, "chewing");
                }
            }
            Special::Constrict => {
                if !self
                    .test(h, Ability::Reflex, 10, "break free of the smothering beak")
                    .success
                {
                    let d = self.rng.roll_total(Dice::d(4));
                    self.hurt_hero(h, d, "smothering");
                }
            }
            Special::Scorch => {
                if !self
                    .test(h, Ability::Grit, DEFAULT_DR, "resist the flames")
                    .success
                {
                    let d = self.rng.roll_total(Dice::d(2));
                    self.hurt_hero(h, d, "burning");
                }
            }
            Special::Concuss => {
                if !self
                    .test(h, Ability::Grit, DEFAULT_DR, "resist the death breath")
                    .success
                {
                    self.heroes[h].add_condition(Condition::Stunned);
                    self.log(Tone::Bad, format!("{name} is stunned by the stench!"));
                }
            }
            Special::HushVenom => {
                if !self
                    .test(h, Ability::Grit, DEFAULT_DR, "resist the venom")
                    .success
                {
                    self.heroes[h].add_condition(Condition::HushVenom);
                    let d = self.rng.roll_total(Dice::d(4));
                    self.log(Tone::Bad, format!("{name} is envenomed!"));
                    self.hurt_hero(h, d, "venom");
                }
            }
            Special::Corrosive => {
                if !self
                    .test(h, Ability::Grit, DEFAULT_DR, "endure the filthy wound")
                    .success
                {
                    let d = self.rng.roll_total(Dice::d(6));
                    self.hurt_hero(h, d, "the rusty blade");
                }
            }
            Special::Beamsweep => {
                if self.heroes[h].armor.is_some()
                    && !self
                        .test(
                            h,
                            Ability::Grit,
                            DEFAULT_DR,
                            "save the armor from the flames",
                        )
                        .success
                {
                    let a = self.heroes[h].armor.take();
                    self.log(
                        Tone::Danger,
                        format!(
                            "{name}'s {} burns away!",
                            a.map(|a| a.name()).unwrap_or_default()
                        ),
                    );
                }
            }
            Special::Frenzy if maxed && allow_followup => {
                self.log(
                    Tone::Danger,
                    format!("{} is frenzied and attacks again!", e.name),
                );
                self.enemy_attack_hero(e, h, false);
            }
            _ => {}
        }
    }

    /// Toxin ticks and round bookkeeping.
    fn end_round(&mut self) {
        for h in self.living_heroes() {
            if self.heroes[h].has(Condition::Toxin) {
                let d = self.rng.roll_total(Dice::d(4));
                self.log(
                    Tone::Bad,
                    format!("Toxin burns in {}'s veins.", self.heroes[h].name),
                );
                self.hurt_hero(h, d, "toxin");
            }
            // Tick round-limited buffs.
            for c in &mut self.heroes[h].conditions {
                match c {
                    Condition::Boost { rounds, .. } | Condition::Surge { rounds } => {
                        *rounds = rounds.saturating_sub(1)
                    }
                    _ => {}
                }
            }
            self.heroes[h].conditions.retain(|c| {
                !matches!(
                    c,
                    Condition::Boost { rounds: 0, .. } | Condition::Surge { rounds: 0 }
                )
            });
        }
        if let Some(c) = self.combat_mut() {
            c.round += 1;
            for e in &mut c.enemies {
                if e.alive() && e.shield_max > 0 && e.shield < e.shield_max {
                    e.shield += 1;
                }
            }
        }
    }

    /// Armor reduction roll (or the fixed value under the "faster combat" option).
    pub fn armor_roll(&mut self, armor: Option<Dice>) -> i32 {
        match armor {
            None => 0,
            Some(d) if self.rules.fixed_armor => d.half(),
            Some(d) => self.rng.roll_total(d),
        }
    }

    fn banish_to_random_room(&mut self, e: Enemy) {
        let here = self.pos;
        let candidates: Vec<Pos> = self
            .dungeon
            .tiles
            .iter()
            .filter(|(p, t)| {
                **p != here
                    && matches!(
                        t.encounter,
                        crate::encounter::Encounter::Cleared | crate::encounter::Encounter::Empty
                    )
            })
            .map(|(p, _)| *p)
            .collect();
        if let Some(p) = self.rng.pick(&candidates).copied() {
            let id = match e.source {
                EnemySource::Monster(id) => id,
                _ => 0,
            };
            if let Some(t) = self.dungeon.tile_mut(p) {
                t.encounter = crate::encounter::Encounter::Monsters {
                    id,
                    enemies: vec![e.clone()],
                };
            }
            self.log(
                Tone::Good,
                format!("{} vanishes — banished elsewhere in the dungeon.", e.name),
            );
        } else {
            self.log(
                Tone::Good,
                format!("{} vanishes into the dark, banished for good.", e.name),
            );
        }
    }

    /// Use an item from a hero's pack. Returns true if it consumed the action.
    pub fn use_pack_item(&mut self, h: usize, idx: usize, in_combat: bool) -> bool {
        let Some(item) = self.heroes[h].pack.get(idx).cloned() else {
            return false;
        };
        let name = self.heroes[h].name.clone();
        match item.kind {
            ItemKind::Potion(p) => {
                self.heroes[h].pack.remove(idx);
                self.events.push(Event::Drink);
                match p {
                    Potion::Healing(d) => {
                        let amount = self.rng.roll_total(d);
                        let healed = self.heroes[h].heal(amount);
                        let cured = self.heroes[h].remove_condition(|c| {
                            matches!(c, Condition::Contaminated | Condition::Static)
                        });
                        self.log(
                            Tone::Good,
                            format!(
                                "{name} drinks {} and recovers {healed} HP{}.",
                                item.name(),
                                if cured { ", purging the infection" } else { "" }
                            ),
                        );
                        self.events.push(Event::HeroHealed {
                            hero: h,
                            amount: healed,
                        });
                    }
                    Potion::Ability(a) => {
                        let rounds = self.rng.die(6) as u8;
                        self.heroes[h].add_condition(Condition::Boost { ability: a, rounds });
                        self.log(
                            Tone::Good,
                            format!(
                                "{name} drinks {} (+2 {} for {rounds} rounds).",
                                item.name(),
                                a.short()
                            ),
                        );
                    }
                    Potion::Surge => {
                        let rounds = self.rng.die(6) as u8;
                        self.heroes[h].add_condition(Condition::Surge { rounds });
                        self.log(
                            Tone::Good,
                            format!("{name} roars with rage (two attacks for {rounds} rounds)!"),
                        );
                    }
                }
                true
            }
            ItemKind::NutrientBrick => {
                self.heroes[h].pack.remove(idx);
                let healed = self.heroes[h].heal(1);
                self.log(Tone::Good, format!("{name} eats a ration (+{healed} HP)."));
                true
            }
            ItemKind::FocusTab { bonus } => {
                self.heroes[h].pack.remove(idx);
                self.heroes[h].add_condition(Condition::Primed { bonus });
                self.log(
                    Tone::Good,
                    format!("{name} chews a focus tab. Edges sharpen (+{bonus} Focus this fight)."),
                );
                true
            }
            ItemKind::Ghostcloak if !in_combat => {
                self.heroes[h].pack.remove(idx);
                self.flags.cloak_tiles = 3;
                self.log(
                    Tone::Good,
                    "The ghostcloak settles over the party: unnoticed for the next 3 chambers."
                        .into(),
                );
                true
            }
            _ => {
                self.log(
                    Tone::Info,
                    format!("{} can't be used like that.", item.name()),
                );
                false
            }
        }
    }
}

fn shield_of(s: Special) -> i32 {
    if let Special::EnergyShield(n) = s {
        n as i32
    } else {
        0
    }
}

fn summarize_enemies(enemies: &[Enemy]) -> String {
    let mut groups: Vec<(String, usize)> = vec![];
    for e in enemies {
        let base = match e.source {
            EnemySource::Monster(id) => bestiary::monster(id)
                .map(|m| m.name.to_string())
                .unwrap_or(e.name.clone()),
            _ => e.name.clone(),
        };
        if let Some(g) = groups.iter_mut().find(|g| g.0 == base) {
            g.1 += 1;
        } else {
            groups.push((base, 1));
        }
    }
    groups
        .into_iter()
        .map(|(n, c)| if c > 1 { format!("{c} × {n}") } else { n })
        .collect::<Vec<_>>()
        .join(", ")
}
