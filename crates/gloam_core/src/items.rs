//! Items, equipment, chips (sigil programs) and implants.

use crate::rng::Dice;
use crate::stats::Ability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reach {
    Melee,
    Ranged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponSpecial {
    /// Breaching tool: can blow open a wall a limited number of times.
    BreachCharge { charges: u8 },
    /// Phase-edged: ignores the armor of phased (out-of-sync) foes.
    PhaseEdge,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weapon {
    pub name: String,
    pub damage: Dice,
    pub reach: Reach,
    /// Edged weapons can cut cables, tear hides and satisfy bladed requests.
    pub edged: bool,
    pub hit_bonus: i8,
    pub special: Option<WeaponSpecial>,
}

impl Weapon {
    pub fn new(name: &str, damage: Dice, reach: Reach, edged: bool) -> Self {
        Weapon {
            name: name.into(),
            damage,
            reach,
            edged,
            hit_bonus: 0,
            special: None,
        }
    }
    pub fn attack_ability(&self) -> Ability {
        match self.reach {
            Reach::Melee => Ability::Brawn,
            Reach::Ranged => Ability::Focus,
        }
    }
}

/// Sigils: spell programs that run from a chip on the hero's rig.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sigil {
    ArcLash,
    Fluxspike,
    NullLance,
    SolarSear,
    SwarmScript,
    DreadStatic,
    Dislocate,
    LanternWard,
    Overwrite,
    ConjureConstruct,
    GlamourMask,
    PocketVoid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigilUse {
    /// Usable only during combat.
    Combat,
    /// Usable only while exploring.
    Exploration,
    /// Usable while bargaining with a contact.
    Bargain,
}

impl Sigil {
    pub const ALL: [Sigil; 12] = [
        Sigil::ArcLash,
        Sigil::Fluxspike,
        Sigil::NullLance,
        Sigil::SolarSear,
        Sigil::SwarmScript,
        Sigil::DreadStatic,
        Sigil::Dislocate,
        Sigil::LanternWard,
        Sigil::Overwrite,
        Sigil::ConjureConstruct,
        Sigil::GlamourMask,
        Sigil::PocketVoid,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Sigil::ArcLash => "Arc Lash chip",
            Sigil::Fluxspike => "Fluxspike chip",
            Sigil::NullLance => "Null Lance chip",
            Sigil::SolarSear => "Solar Sear chip",
            Sigil::SwarmScript => "Swarm Script chip",
            Sigil::DreadStatic => "Dread Static chip",
            Sigil::Dislocate => "Dislocate chip",
            Sigil::LanternWard => "Lantern Ward chip",
            Sigil::Overwrite => "Overwrite chip",
            Sigil::ConjureConstruct => "Conjure Construct chip",
            Sigil::GlamourMask => "Glamour Mask chip",
            Sigil::PocketVoid => "Pocket Void chip",
        }
    }
    pub fn damage(self) -> Option<Dice> {
        match self {
            Sigil::ArcLash => Some(Dice::d(6)),
            Sigil::Fluxspike => Some(Dice::d(8)),
            Sigil::NullLance => Some(Dice::d(10)),
            Sigil::SolarSear => Some(Dice::d(12)),
            Sigil::SwarmScript => Some(Dice::d(6)),
            _ => None,
        }
    }
    /// Maximum number of enemies affected.
    pub fn targets(self) -> usize {
        if self == Sigil::SwarmScript { 3 } else { 1 }
    }
    pub fn base_dr(self) -> i32 {
        if self == Sigil::GlamourMask { 9 } else { 10 }
    }
    pub fn usage(self) -> SigilUse {
        match self {
            Sigil::LanternWard => SigilUse::Exploration,
            Sigil::GlamourMask => SigilUse::Bargain,
            _ => SigilUse::Combat,
        }
    }
    pub fn needs_target(self) -> bool {
        matches!(
            self,
            Sigil::ArcLash
                | Sigil::Fluxspike
                | Sigil::NullLance
                | Sigil::SolarSear
                | Sigil::DreadStatic
                | Sigil::Dislocate
                | Sigil::Overwrite
                | Sigil::PocketVoid
        )
    }
    pub fn description(self) -> &'static str {
        match self {
            Sigil::ArcLash => "A whip of lumen-lightning: d6 damage, ignores armor.",
            Sigil::Fluxspike => "A spike of unstable flux: d8 damage, ignores armor.",
            Sigil::NullLance => "A lance that unwrites matter: d10 damage, ignores armor.",
            Sigil::SolarSear => "A pocket sun: d12 damage, ignores armor.",
            Sigil::SwarmScript => {
                "Nano-moths pour out: d6 damage to up to 3 enemies, ignores armor."
            }
            Sigil::DreadStatic => "Broadcast pure dread: a non-boss foe bolts from the fight.",
            Sigil::Dislocate => "Folds a non-boss foe to a random chamber of the sector.",
            Sigil::LanternWard => {
                "Out of combat: a wall of light. The next non-boss foes behind a door cannot pass it."
            }
            Sigil::Overwrite => {
                "Hijacks a non-boss foe: it fights for you this battle and the next, then leaves."
            }
            Sigil::ConjureConstruct => {
                "Assembles a random construct from loose lumen to fight for you this battle."
            }
            Sigil::GlamourMask => {
                "Out of combat: a flawless social mask. You win your next bargain. Chip DR 9."
            }
            Sigil::PocketVoid => {
                "Opens a hungry pocket-void under one non-boss foe and drops it out of the world."
            }
        }
    }
    pub fn is_damage(self) -> bool {
        self.damage().is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chip {
    pub sigil: Sigil,
    /// Number of runs; each raises the DR by 2 and the backlash die.
    pub uses: u8,
}

impl Chip {
    pub fn new(sigil: Sigil) -> Self {
        Chip { sigil, uses: 0 }
    }
    pub fn dr(&self) -> i32 {
        self.sigil.base_dr() + 2 * self.uses as i32
    }
    pub fn backlash(&self) -> Dice {
        (0..self.uses).fold(Dice::d(4), |d, _| d.step_up())
    }
}

/// Cyberware: permanent bonuses with a cost. Two implant slots per hero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Implant {
    ReflexWeave,
    MuscleLattice,
    CortexLens,
    DermalPlate,
    PainGovernor,
    ArcConduit,
    HemalPump,
    TargetingEye,
}

impl Implant {
    pub const ALL: [Implant; 8] = [
        Implant::ReflexWeave,
        Implant::MuscleLattice,
        Implant::CortexLens,
        Implant::DermalPlate,
        Implant::PainGovernor,
        Implant::ArcConduit,
        Implant::HemalPump,
        Implant::TargetingEye,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Implant::ReflexWeave => "Reflex Weave",
            Implant::MuscleLattice => "Muscle Lattice",
            Implant::CortexLens => "Cortex Lens",
            Implant::DermalPlate => "Dermal Plate",
            Implant::PainGovernor => "Pain Governor",
            Implant::ArcConduit => "Arc Conduit",
            Implant::HemalPump => "Hemal Pump",
            Implant::TargetingEye => "Targeting Eye",
        }
    }
    /// Ability modifiers (bonus and drawback).
    pub fn mods(self) -> &'static [(Ability, i8)] {
        match self {
            Implant::ReflexWeave => &[(Ability::Reflex, 2), (Ability::Focus, -1)],
            Implant::MuscleLattice => &[(Ability::Brawn, 2), (Ability::Reflex, -1)],
            Implant::CortexLens => &[(Ability::Focus, 2), (Ability::Grit, -1)],
            Implant::DermalPlate => &[(Ability::Reflex, -1)],
            Implant::PainGovernor => &[(Ability::Grit, 2), (Ability::Focus, -1)],
            Implant::ArcConduit => &[(Ability::Brawn, -1)],
            Implant::HemalPump => &[(Ability::Grit, -1)],
            Implant::TargetingEye => &[],
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Implant::ReflexWeave => "+2 REF, −1 FOC. Nerve-weave that outruns thought.",
            Implant::MuscleLattice => "+2 BRN, −1 REF. Braided myomer under the skin.",
            Implant::CortexLens => "+2 FOC, −1 GRT. Overclocked perception; the body pays.",
            Implant::DermalPlate => "Every hit against you is reduced by 1 (min 1); −1 REF.",
            Implant::PainGovernor => "+2 GRT, −1 FOC. Dulls the signal that says stop.",
            Implant::ArcConduit => "Chips you run are 2 DR easier; −1 BRN.",
            Implant::HemalPump => "Recover 1 HP in every new chamber; −1 GRT.",
            Implant::TargetingEye => "+1 to hit with ranged weapons.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Potion {
    /// +2 to an ability for d6 combat rounds.
    Ability(Ability),
    /// Two attacks per turn for d6 combat rounds ("surge").
    Surge,
    /// Restores the given dice of HP.
    Healing(Dice),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemKind {
    Weapon(Weapon),
    Armor {
        name: String,
        reduction: Dice,
    },
    Chip(Chip),
    Implant(Implant),
    /// Stim: a one-shot injector.
    Potion(Potion),
    /// A plain access chit: opens a locked door, 50% chance to burn out.
    AccessChit,
    /// Opens any locked door, always burns out.
    OverrideKey,
    /// FOC DR10 to unlock; breaks on the first failure.
    BypassRig,
    /// Scout drone: peek behind one door (1 use).
    ScoutDrone,
    /// Lumen lens: peek behind doors, a few uses.
    LumenLens {
        uses: u8,
    },
    /// +1 damage with every weapon.
    ServoGauntlets,
    /// Escape a fight without a REF test (1 use).
    PhaseSoles,
    /// +X Focus for the next fight or encounter (1 use).
    FocusTab {
        bonus: i8,
    },
    /// Auto-succeed the next bargain.
    RapportPatch,
    /// Revives its bearer once.
    SecondBreathCoil,
    /// Pass through up to 3 tiles unnoticed (foes ignore you).
    Ghostcloak,
    /// +1 to hit all non-boss foes (passive).
    ThreatCodex,
    /// Energy shield: absorbs this many damage at the start of each fight (recharges between fights).
    ShieldCell {
        capacity: u8,
    },
    /// Food for hungry contacts; also restores 1 HP.
    NutrientBrick,
    /// A valuable with no use other than selling.
    Salvage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub kind: ItemKind,
    /// Shop value in scrip.
    pub value: u32,
    /// Optional display name override.
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Weapon,
    Armor,
    Chip,
    Implant,
    Pack,
}

pub const MAX_WEAPONS: usize = 2;
pub const MAX_CHIPS: usize = 3;
pub const MAX_IMPLANTS: usize = 2;
pub const MAX_PACK: usize = 8;

impl Item {
    pub fn new(kind: ItemKind, value: u32) -> Self {
        Item {
            kind,
            value,
            label: None,
        }
    }
    pub fn labelled(kind: ItemKind, value: u32, label: &str) -> Self {
        Item {
            kind,
            value,
            label: Some(label.into()),
        }
    }

    pub fn slot(&self) -> Slot {
        match self.kind {
            ItemKind::Weapon(_) => Slot::Weapon,
            ItemKind::Armor { .. } => Slot::Armor,
            ItemKind::Chip(_) => Slot::Chip,
            ItemKind::Implant(_) => Slot::Implant,
            _ => Slot::Pack,
        }
    }

    pub fn name(&self) -> String {
        if let Some(l) = &self.label {
            return l.clone();
        }
        match &self.kind {
            ItemKind::Weapon(w) => w.name.clone(),
            ItemKind::Armor { name, .. } => name.clone(),
            ItemKind::Chip(s) => s.sigil.name().into(),
            ItemKind::Implant(i) => i.name().into(),
            ItemKind::Potion(p) => match p {
                Potion::Ability(a) => format!("{} stim", a.name()),
                Potion::Surge => "Surge stim".into(),
                Potion::Healing(d) => match d.sides {
                    2 => "Patch stim".into(),
                    4 => "Mend stim".into(),
                    6 => "Rally stim".into(),
                    8 => "Revive stim".into(),
                    _ => "Phoenix stim".into(),
                },
            },
            ItemKind::AccessChit => "Access chit".into(),
            ItemKind::OverrideKey => "Override key".into(),
            ItemKind::BypassRig => "Bypass rig".into(),
            ItemKind::ScoutDrone => "Scout drone".into(),
            ItemKind::LumenLens { .. } => "Lumen lens".into(),
            ItemKind::ServoGauntlets => "Servo gauntlets".into(),
            ItemKind::PhaseSoles => "Phase soles".into(),
            ItemKind::FocusTab { bonus } => {
                if *bonus >= 2 {
                    "Deep-focus tab".into()
                } else {
                    "Focus tab".into()
                }
            }
            ItemKind::RapportPatch => "Rapport patch".into(),
            ItemKind::SecondBreathCoil => "Second-breath coil".into(),
            ItemKind::Ghostcloak => "Ghostcloak".into(),
            ItemKind::ThreatCodex => "Threat codex".into(),
            ItemKind::ShieldCell { capacity } => format!("Shield cell ({capacity})"),
            ItemKind::NutrientBrick => "Nutrient brick".into(),
            ItemKind::Salvage => "Salvage".into(),
        }
    }

    /// One-line rules summary shown in tooltips.
    pub fn summary(&self) -> String {
        match &self.kind {
            ItemKind::Weapon(w) => {
                let mut s = format!(
                    "{} weapon, {} damage ({} to hit)",
                    if w.reach == Reach::Melee {
                        "Melee"
                    } else {
                        "Ranged"
                    },
                    w.damage,
                    w.attack_ability().short()
                );
                if w.hit_bonus != 0 {
                    s += &format!(", {:+} to hit", w.hit_bonus);
                }
                match w.special {
                    Some(WeaponSpecial::BreachCharge { charges }) if charges > 0 => {
                        s += ". Can breach one wall"
                    }
                    Some(WeaponSpecial::PhaseEdge) => s += ". Ignores the armor of phased foes",
                    _ => {}
                }
                s
            }
            ItemKind::Armor { reduction, .. } => {
                format!("Armor: reduces damage taken by {reduction} (min 1)")
            }
            ItemKind::Chip(s) => format!(
                "{} Test FOC DR{}; on failure take {} and the chip burns out.",
                s.sigil.description(),
                s.dr(),
                s.backlash()
            ),
            ItemKind::Implant(i) => i.description().into(),
            ItemKind::Potion(Potion::Ability(a)) => {
                format!("+2 {} for d6 combat rounds.", a.name())
            }
            ItemKind::Potion(Potion::Surge) => "Two attacks per turn for d6 combat rounds.".into(),
            ItemKind::Potion(Potion::Healing(d)) => {
                format!("Restores {d} HP and purges Static and contamination. Takes a combat turn.")
            }
            ItemKind::AccessChit => "Opens a locked door. 50% chance it burns out.".into(),
            ItemKind::OverrideKey => "Opens any locked door, then burns out.".into(),
            ItemKind::BypassRig => "FOC DR10 to open a locked door. Breaks on a failure.".into(),
            ItemKind::ScoutDrone => "Peek behind a door before entering. 1 use.".into(),
            ItemKind::LumenLens { uses } => {
                format!("Peek behind a door before entering. {uses} uses left.")
            }
            ItemKind::ServoGauntlets => "+1 damage with every weapon (passive).".into(),
            ItemKind::PhaseSoles => "Escape a fight without a test. 1 use.".into(),
            ItemKind::FocusTab { bonus } => format!("+{bonus} Focus for your next fight. 1 use."),
            ItemKind::RapportPatch => "Automatically win your next bargain.".into(),
            ItemKind::SecondBreathCoil => {
                "Brings its bearer back from death once, at 1 HP (passive).".into()
            }
            ItemKind::Ghostcloak => "Drift through the next 3 chambers unnoticed by foes.".into(),
            ItemKind::ThreatCodex => "+1 to hit all non-boss foes (passive).".into(),
            ItemKind::ShieldCell { capacity } => {
                format!("Energy shield: absorbs {capacity} damage each fight, then recharges.")
            }
            ItemKind::NutrientBrick => "Food. Restores 1 HP — or feeds a hungry contact.".into(),
            ItemKind::Salvage => format!("Worth {} scrip to any merchant.", self.value),
        }
    }

    pub fn is_potion(&self) -> bool {
        matches!(self.kind, ItemKind::Potion(_))
    }
    pub fn is_damage_chip(&self) -> bool {
        matches!(&self.kind, ItemKind::Chip(s) if s.sigil.is_damage())
    }
}

// ---- Constructors for common items -------------------------------------------------------

pub fn melee(name: &str, die: u8, edged: bool, value: u32) -> Item {
    Item::new(
        ItemKind::Weapon(Weapon::new(name, Dice::d(die), Reach::Melee, edged)),
        value,
    )
}
pub fn ranged(name: &str, die: u8, value: u32) -> Item {
    Item::new(
        ItemKind::Weapon(Weapon::new(name, Dice::d(die), Reach::Ranged, false)),
        value,
    )
}
pub fn armor(name: &str, die: u8, value: u32) -> Item {
    Item::new(
        ItemKind::Armor {
            name: name.into(),
            reduction: Dice::d(die),
        },
        value,
    )
}
pub fn chip(sigil: Sigil, value: u32) -> Item {
    Item::new(ItemKind::Chip(Chip::new(sigil)), value)
}
pub fn healing(die: u8, value: u32) -> Item {
    Item::new(ItemKind::Potion(Potion::Healing(Dice::d(die))), value)
}
pub fn implant(i: Implant, value: u32) -> Item {
    Item::new(ItemKind::Implant(i), value)
}
pub fn shield_cell(capacity: u8, value: u32) -> Item {
    Item::new(ItemKind::ShieldCell { capacity }, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chip_difficulty_escalates() {
        let mut s = Chip::new(Sigil::ArcLash);
        assert_eq!((s.dr(), s.backlash()), (10, Dice::d(4)));
        s.uses = 2;
        assert_eq!((s.dr(), s.backlash()), (14, Dice::d(8)));
        assert_eq!(Chip::new(Sigil::GlamourMask).dr(), 9);
    }
}
