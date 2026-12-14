//! Player characters, conditions and companions.

use crate::items::*;
use crate::rng::{Dice, Rng};
use crate::stats::{Abilities, Ability};
use crate::treasure;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Condition {
    /// Lose 1 HP per chamber entered (never below 1). Cured by healing.
    Contaminated,
    /// Overclocked nerves: Grit +2, Reflex −1 until any HP is restored.
    Overclocked,
    /// Static from the Hush: −1 Focus until cured by healing or levelling up.
    Static,
    /// Leech graft: heal by damage dealt; lose 1 HP per chamber entered.
    Leech,
    /// −1 to defend for the given number of chambers.
    Ringing { tiles: u8 },
    /// Chips will not run during the next combat.
    Jammed,
    /// d4 damage each round for the rest of the fight.
    Toxin,
    /// Hush venom: d4 each turn until a Grit test is passed.
    HushVenom,
    /// −1 to hit for the rest of the fight.
    Glitched,
    /// Cannot attack next turn.
    Entangled,
    /// Next turn is skipped.
    Stunned,
    /// +2 to an ability for some combat rounds.
    Boost { ability: Ability, rounds: u8 },
    /// Two attacks per turn for some combat rounds.
    Surge { rounds: u8 },
    /// +X Focus for the next combat (focus tabs).
    Primed { bonus: i8 },
    /// Auto-succeed next bargain.
    Charmed,
}

impl Condition {
    pub fn name(&self) -> String {
        match self {
            Condition::Contaminated => "Contaminated".into(),
            Condition::Overclocked => "Overclocked".into(),
            Condition::Static => "Static".into(),
            Condition::Leech => "Leech graft".into(),
            Condition::Ringing { tiles } => format!("Ringing ({tiles} chambers)"),
            Condition::Jammed => "Jammed".into(),
            Condition::Toxin => "Toxin".into(),
            Condition::HushVenom => "Hush venom".into(),
            Condition::Glitched => "Glitched".into(),
            Condition::Entangled => "Entangled".into(),
            Condition::Stunned => "Stunned".into(),
            Condition::Boost { ability, rounds } => {
                format!("+2 {} ({rounds} rds)", ability.short())
            }
            Condition::Surge { rounds } => format!("Surge ({rounds} rds)"),
            Condition::Primed { bonus } => format!("+{bonus} FOC next fight"),
            Condition::Charmed => "Smooth-talking".into(),
        }
    }
    pub fn description(&self) -> &'static str {
        match self {
            Condition::Contaminated => {
                "Lose 1 HP for each chamber you enter (never below 1). Healing cures it."
            }
            Condition::Overclocked => "Grit +2, Reflex −1 until you restore any HP.",
            Condition::Static => "Focus −1. Healing or a level-up cures it.",
            Condition::Leech => {
                "You heal HP equal to damage you deal, but lose 1 HP per chamber entered."
            }
            Condition::Ringing { .. } => "−1 to defend while it lasts.",
            Condition::Jammed => "Your chips will not run during your next fight.",
            Condition::Toxin => "d4 damage at the end of each round of this fight.",
            Condition::HushVenom => "d4 damage each turn until you pass a Grit DR12 test.",
            Condition::Glitched => "−1 to hit for the rest of this fight.",
            Condition::Entangled => "You cannot attack this turn.",
            Condition::Stunned => "Your next turn is skipped.",
            Condition::Boost { .. } => "+2 to the ability for a few combat rounds.",
            Condition::Surge { .. } => "Two attacks per turn for a few combat rounds.",
            Condition::Primed { .. } => "Bonus Focus during your next fight.",
            Condition::Charmed => "You will win your next bargain.",
        }
    }
    pub fn is_harmful(&self) -> bool {
        !matches!(
            self,
            Condition::Boost { .. }
                | Condition::Surge { .. }
                | Condition::Primed { .. }
                | Condition::Charmed
                | Condition::Overclocked
        )
    }
    /// Conditions that end when a fight ends.
    pub fn combat_only(&self) -> bool {
        matches!(
            self,
            Condition::Toxin
                | Condition::HushVenom
                | Condition::Glitched
                | Condition::Entangled
                | Condition::Stunned
                | Condition::Boost { .. }
                | Condition::Surge { .. }
        )
    }
}

/// Visual identity for a hero: a procedural sprite seed plus a palette tint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appearance {
    pub seed: u32,
    pub tint: u8,
}

/// Starting kits. Each biases one ability and grants a distinct opening loadout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Archetype {
    Bruiser,
    Gunhand,
    Threadwright,
    Rigger,
    Mender,
    Shade,
}

impl Archetype {
    pub const ALL: [Archetype; 6] = [
        Archetype::Bruiser,
        Archetype::Gunhand,
        Archetype::Threadwright,
        Archetype::Rigger,
        Archetype::Mender,
        Archetype::Shade,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Archetype::Bruiser => "Bruiser",
            Archetype::Gunhand => "Gunhand",
            Archetype::Threadwright => "Threadwright",
            Archetype::Rigger => "Rigger",
            Archetype::Mender => "Mender",
            Archetype::Shade => "Shade",
        }
    }
    pub fn blurb(self) -> &'static str {
        match self {
            Archetype::Bruiser => "Monoblade and plate. +1 BRN.",
            Archetype::Gunhand => "Rivet pistol and a steady eye. +1 FOC.",
            Archetype::Threadwright => "Unlicensed caster with two chips. +1 FOC.",
            Archetype::Rigger => "Cortex Lens implant, bypass rig and a scout drone. +1 FOC.",
            Archetype::Mender => "Stims, a shield cell and a hard head. +1 GRT.",
            Archetype::Shade => "Whisper knife, phase soles, light feet. +1 REF.",
        }
    }
    pub fn key_ability(self) -> Ability {
        match self {
            Archetype::Bruiser => Ability::Brawn,
            Archetype::Gunhand | Archetype::Threadwright | Archetype::Rigger => Ability::Focus,
            Archetype::Mender => Ability::Grit,
            Archetype::Shade => Ability::Reflex,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hero {
    pub id: u32,
    pub name: String,
    pub archetype: Archetype,
    pub appearance: Appearance,
    pub level: u32,
    pub abilities: Abilities,
    pub hp: i32,
    pub max_hp: i32,
    pub luck: u8,
    /// When armed, the next failed roll is automatically rerolled at the cost of 1 Luck.
    pub luck_armed: bool,
    pub armor: Option<Item>,
    pub weapons: Vec<Item>,
    pub chips: Vec<Item>,
    pub implants: Vec<Item>,
    pub pack: Vec<Item>,
    pub conditions: Vec<Condition>,
    pub alive: bool,
    pub kills: u32,
    /// Once-per-character scenario options already taken, by key.
    pub used_once: Vec<String>,
    /// Energy shield points left in the current fight (refilled from shield cells at fight start).
    #[serde(default)]
    pub shield: i32,
}

pub const STARTING_NAMES: [&str; 24] = [
    "Vex", "Marrow", "Juno", "Kestrel", "Rill", "Sable", "Ash", "Ione", "Dray", "Neve", "Corvo",
    "Tamsin", "Quill", "Brigid", "Hollis", "Pike", "Oona", "Zed", "Calla", "Rook", "Wren", "Isko",
    "Mara", "Tobin",
];

impl Hero {
    /// Roll a new Delver with the archetype's kit.
    pub fn roll(rng: &mut Rng, id: u32, name: String, archetype: Archetype) -> Hero {
        let mut abilities = Abilities::roll(rng);
        abilities.adjust(archetype.key_ability(), 1);
        let max_hp = (6 + rng.die(6) as i32 + abilities.grit as i32).max(1);
        let luck = rng.die(4) as u8;
        let (weapons, armor_item, chips, implants, mut pack) = match archetype {
            Archetype::Bruiser => (
                vec![melee("Monoblade", 8, true, 40)],
                Some(armor("Plate vest", 4, 70)),
                vec![],
                vec![],
                vec![healing(4, 30)],
            ),
            Archetype::Gunhand => (
                vec![ranged("Rivet pistol", 8, 30), melee("Shiv", 4, true, 10)],
                Some(armor("Padded coat", 2, 50)),
                vec![],
                vec![],
                vec![healing(4, 30)],
            ),
            Archetype::Threadwright => (
                vec![melee("Arc rod", 4, false, 10)],
                Some(armor("Padded coat", 2, 50)),
                vec![chip(Sigil::Fluxspike, 40), chip(Sigil::ArcLash, 20)],
                vec![],
                vec![healing(4, 30)],
            ),
            Archetype::Rigger => (
                vec![ranged("Scrap pistol", 6, 20)],
                Some(armor("Padded coat", 2, 50)),
                vec![chip(Sigil::ArcLash, 20)],
                vec![implant(Implant::CortexLens, 90)],
                vec![
                    Item::new(ItemKind::BypassRig, 10),
                    Item::new(ItemKind::ScoutDrone, 30),
                    healing(4, 30),
                ],
            ),
            Archetype::Mender => (
                vec![melee("Shiv", 4, true, 10)],
                Some(armor("Padded coat", 2, 50)),
                vec![],
                vec![],
                vec![healing(4, 30), healing(4, 30), shield_cell(2, 40)],
            ),
            Archetype::Shade => (
                vec![melee("Whisper knife", 6, true, 30)],
                Some(armor("Padded coat", 2, 50)),
                vec![],
                vec![],
                vec![
                    Item::new(ItemKind::PhaseSoles, 35),
                    Item::new(ItemKind::BypassRig, 10),
                    healing(4, 30),
                ],
            ),
        };
        pack.push(treasure::ration());
        Hero {
            id,
            name,
            archetype,
            appearance: Appearance {
                seed: rng.next_u32(),
                tint: rng.die(6) as u8 - 1,
            },
            level: 1,
            abilities,
            hp: max_hp,
            max_hp,
            luck,
            luck_armed: false,
            armor: armor_item,
            weapons,
            chips,
            implants,
            pack,
            conditions: vec![],
            alive: true,
            kills: 0,
            used_once: vec![],
            shield: 0,
        }
    }

    /// Optional creation rule: swap two ability modifiers (HP follows Grit).
    pub fn swap_abilities(&mut self, a: Ability, b: Ability) {
        if a == b {
            return;
        }
        let (va, vb) = (self.abilities.get(a), self.abilities.get(b));
        let old_t = self.abilities.grit as i32;
        *self.abilities.get_mut(a) = vb;
        *self.abilities.get_mut(b) = va;
        let delta = self.abilities.grit as i32 - old_t;
        self.max_hp = (self.max_hp + delta).max(1);
        self.hp = self.max_hp;
    }

    /// Effective ability modifier including conditions and implants.
    pub fn ability(&self, a: Ability) -> i32 {
        let mut v = self.abilities.get(a) as i32;
        for c in &self.conditions {
            v += match (c, a) {
                (Condition::Overclocked, Ability::Grit) => 2,
                (Condition::Overclocked, Ability::Reflex) => -1,
                (Condition::Static, Ability::Focus) => -1,
                (Condition::Boost { ability, .. }, x) if *ability == x => 2,
                (Condition::Primed { bonus }, Ability::Focus) => *bonus as i32,
                _ => 0,
            };
        }
        for it in &self.implants {
            if let ItemKind::Implant(i) = &it.kind {
                v += i
                    .mods()
                    .iter()
                    .filter(|(x, _)| *x == a)
                    .map(|(_, n)| *n as i32)
                    .sum::<i32>();
            }
        }
        v
    }

    pub fn has_implant(&self, which: Implant) -> bool {
        self.implants
            .iter()
            .any(|i| matches!(&i.kind, ItemKind::Implant(x) if *x == which))
    }

    /// Total shield capacity from carried shield cells.
    pub fn shield_capacity(&self) -> i32 {
        self.pack
            .iter()
            .map(|i| {
                if let ItemKind::ShieldCell { capacity } = i.kind {
                    capacity as i32
                } else {
                    0
                }
            })
            .sum()
    }

    pub fn has(&self, c: Condition) -> bool {
        self.conditions.contains(&c)
    }
    pub fn has_kind(&self, f: impl Fn(&Condition) -> bool) -> bool {
        self.conditions.iter().any(f)
    }
    pub fn add_condition(&mut self, c: Condition) {
        // Replace same-kind conditions so durations refresh instead of stacking.
        let same_kind = |x: &Condition| match (x, &c) {
            (Condition::Boost { ability: a, .. }, Condition::Boost { ability: b, .. }) => a == b,
            _ => std::mem::discriminant(x) == std::mem::discriminant(&c),
        };
        self.conditions.retain(|x| !same_kind(x));
        self.conditions.push(c);
    }
    pub fn remove_condition(&mut self, f: impl Fn(&Condition) -> bool) -> bool {
        let before = self.conditions.len();
        self.conditions.retain(|c| !f(c));
        before != self.conditions.len()
    }

    pub fn armor_dice(&self) -> Option<Dice> {
        match &self.armor {
            Some(Item {
                kind: ItemKind::Armor { reduction, .. },
                ..
            }) => Some(*reduction),
            _ => None,
        }
    }

    pub fn weapon(&self, idx: usize) -> Option<&Weapon> {
        match self.weapons.get(idx).map(|i| &i.kind) {
            Some(ItemKind::Weapon(w)) => Some(w),
            _ => None,
        }
    }

    pub fn has_pack(&self, f: impl Fn(&ItemKind) -> bool) -> bool {
        self.pack.iter().any(|i| f(&i.kind))
    }
    pub fn take_pack(&mut self, f: impl Fn(&ItemKind) -> bool) -> Option<Item> {
        let idx = self.pack.iter().position(|i| f(&i.kind))?;
        Some(self.pack.remove(idx))
    }
    pub fn damage_bonus(&self) -> i32 {
        if self.has_pack(|k| matches!(k, ItemKind::ServoGauntlets)) {
            1
        } else {
            0
        }
    }

    /// Heal and return the amount actually restored. Healing ends overclocking.
    pub fn heal(&mut self, amount: i32) -> i32 {
        let before = self.hp;
        self.hp = (self.hp + amount.max(0)).min(self.max_hp);
        let healed = self.hp - before;
        if healed > 0 {
            self.remove_condition(|c| matches!(c, Condition::Overclocked));
        }
        healed
    }

    /// Can this hero carry another item of the given slot?
    pub fn has_room(&self, slot: Slot) -> bool {
        match slot {
            Slot::Weapon => self.weapons.len() < MAX_WEAPONS,
            Slot::Chip => self.chips.len() < MAX_CHIPS,
            Slot::Implant => self.implants.len() < MAX_IMPLANTS,
            Slot::Pack => self.pack.len() < MAX_PACK,
            Slot::Armor => self.armor.is_none(),
        }
    }

    /// Store an item. Returns it back if there is no room.
    pub fn store(&mut self, item: Item) -> Result<(), Item> {
        if !self.has_room(item.slot()) {
            return Err(item);
        }
        match item.slot() {
            Slot::Weapon => self.weapons.push(item),
            Slot::Chip => self.chips.push(item),
            Slot::Implant => self.implants.push(item),
            Slot::Pack => self.pack.push(item),
            Slot::Armor => self.armor = Some(item),
        }
        Ok(())
    }

    pub fn item_count(&self) -> usize {
        self.weapons.len()
            + self.chips.len()
            + self.implants.len()
            + self.pack.len()
            + self.armor.iter().count()
    }
}

/// An ally, drone, construct or hijacked monster fighting alongside the party.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Companion {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub damage: Option<Dice>,
    pub armor: Option<Dice>,
    pub kind: CompanionKind,
    /// Leaves after this many fights (None = permanent).
    pub fights_left: Option<u8>,
    /// Sprite seed for the UI.
    pub seed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionKind {
    Fighter,
    /// A light source or targeting beacon: +2 to hit for the party, does not fight.
    Beacon,
    /// Scout drone: reveals what lies behind doors; flees at the sight of monsters.
    Drone,
    /// A shifty ally: 50% chance to betray the party before each fight.
    Turncoat,
    /// A client who must be kept alive until the sector boss falls.
    Client,
    /// Hijacked or conjured creature.
    Construct,
}

impl Companion {
    pub fn fighter(
        name: &str,
        hp: i32,
        damage: Dice,
        armor: Option<Dice>,
        kind: CompanionKind,
        seed: u32,
    ) -> Self {
        Companion {
            name: name.into(),
            hp,
            max_hp: hp,
            damage: Some(damage),
            armor,
            kind,
            fights_left: None,
            seed,
        }
    }
    pub fn can_fight(&self) -> bool {
        self.damage.is_some() && self.hp > 0
    }
}
