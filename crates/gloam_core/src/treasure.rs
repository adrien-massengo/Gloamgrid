//! Equipment catalogue: treasure drops and shop stock come from the same keyed table.
//!
//! Each entry has a stable string `key` (used by scenarios, tests and saves of nothing else),
//! the earliest sector it appears in (`tier`, 1..=5), whether shops may stock it, and a
//! constructor. Add entries to [`CATALOG`]; `validate()` in tests checks the invariants.

use crate::items::*;
use crate::rng::{Dice, Rng};
use crate::stats::Ability;

pub struct Entry {
    pub key: &'static str,
    /// Earliest sector (depth) in which this appears as random treasure.
    pub tier: u8,
    /// May a shop stock it?
    pub shop: bool,
    pub make: fn() -> Item,
}

macro_rules! e {
    ($key:expr, $tier:expr, $shop:expr, $make:expr) => {
        Entry {
            key: $key,
            tier: $tier,
            shop: $shop,
            make: $make,
        }
    };
}

pub static CATALOG: &[Entry] = &[
    // ---- Weapons: melee ----
    e!("shiv", 1, true, || melee("Shiv", 4, true, 10)),
    e!("pipe_club", 1, true, || melee("Sump cudgel", 6, false, 20)),
    e!("monoblade", 1, true, || melee("Monoblade", 8, true, 40)),
    e!("arc_maul", 2, true, || melee("Arc maul", 10, false, 80)),
    e!("whisper_knife", 2, true, || Item::new(
        ItemKind::Weapon(Weapon {
            hit_bonus: 1,
            ..Weapon::new("Whisper knife", Dice::d(4), Reach::Melee, true)
        }),
        30,
    )),
    e!("rebar_axe", 2, true, || melee("Rebar axe", 8, true, 50)),
    e!("thermal_lance", 4, true, || melee(
        "Thermal lance",
        10,
        true,
        120
    )),
    e!("phase_blade", 3, true, || Item::new(
        ItemKind::Weapon(Weapon {
            special: Some(WeaponSpecial::PhaseEdge),
            ..Weapon::new("Phase blade", Dice::d(8), Reach::Melee, true)
        }),
        110,
    )),
    e!("breach_hammer", 3, true, || Item::new(
        ItemKind::Weapon(Weapon {
            special: Some(WeaponSpecial::BreachCharge { charges: 1 }),
            ..Weapon::new("Breach hammer", Dice::d(8), Reach::Melee, false)
        }),
        100,
    )),
    e!("voltaic_baton", 2, true, || melee(
        "Voltaic baton",
        6,
        false,
        60
    )),
    // ---- Weapons: ranged ----
    e!("rivet_slinger", 1, true, || ranged("Rivet slinger", 4, 10)),
    e!("scrap_pistol", 1, true, || ranged("Scrap pistol", 6, 20)),
    e!("rivet_pistol", 2, true, || ranged("Rivet pistol", 6, 30)),
    e!("rail_carbine", 2, true, || ranged("Rail carbine", 8, 50)),
    e!("coil_rifle", 3, true, || ranged("Coil rifle", 10, 80)),
    e!("flechette_gun", 2, true, || ranged("Flechette gun", 6, 40)),
    e!("arc_caster", 3, true, || Item::new(
        ItemKind::Weapon(Weapon {
            hit_bonus: 1,
            ..Weapon::new("Arc caster", Dice::d(6), Reach::Ranged, false)
        }),
        70,
    )),
    e!("stunner_rifle", 3, true, || ranged("Stunner rifle", 8, 60)),
    e!("needle_smg", 2, true, || Item::new(
        ItemKind::Weapon(Weapon {
            hit_bonus: 1,
            ..Weapon::new("Needle SMG", Dice::d(4), Reach::Ranged, false)
        }),
        45,
    )),
    e!("sunbeam_projector", 5, false, || ranged(
        "Sunbeam projector",
        10,
        150
    )),
    // ---- Armor ----
    e!("padded_coat", 1, true, || armor("Padded coat", 2, 50)),
    e!("scav_mail", 1, true, || armor("Scav mail", 4, 80)),
    e!("plate_vest", 2, true, || armor("Plate vest", 4, 90)),
    e!("wardweave_robe", 2, true, || armor(
        "Wardweave robe",
        4,
        100
    )),
    e!("riot_harness", 3, true, || armor("Riot harness", 6, 130)),
    e!("ceramic_shell", 4, true, || armor("Ceramic shell", 6, 140)),
    e!("aegis_suit", 5, false, || armor("Aegis suit", 8, 200)),
    // ---- Shield cells ----
    e!("shield_cell_2", 1, true, || shield_cell(2, 60)),
    e!("shield_cell_3", 2, true, || shield_cell(3, 90)),
    e!("shield_cell_5", 4, true, || shield_cell(5, 150)),
    // ---- Stims ----
    e!("patch_stim", 1, true, || healing(2, 20)),
    e!("mend_stim", 1, true, || healing(4, 30)),
    e!("rally_stim", 2, true, || healing(6, 40)),
    e!("revive_stim", 3, true, || healing(8, 50)),
    e!("phoenix_stim", 4, false, || healing(10, 80)),
    e!("surge_stim", 2, true, || Item::new(
        ItemKind::Potion(Potion::Surge),
        40
    )),
    e!("brawn_stim", 1, true, || Item::new(
        ItemKind::Potion(Potion::Ability(Ability::Brawn)),
        40
    )),
    e!("reflex_stim", 1, true, || Item::new(
        ItemKind::Potion(Potion::Ability(Ability::Reflex)),
        40
    )),
    e!("focus_stim", 2, true, || Item::new(
        ItemKind::Potion(Potion::Ability(Ability::Focus)),
        40
    )),
    e!("grit_stim", 2, true, || Item::new(
        ItemKind::Potion(Potion::Ability(Ability::Grit)),
        40
    )),
    // ---- Chips ----
    e!("chip_arc_lash", 1, true, || chip(Sigil::ArcLash, 20)),
    e!("chip_lantern_ward", 1, true, || chip(
        Sigil::LanternWard,
        30
    )),
    e!("chip_glamour_mask", 2, true, || chip(
        Sigil::GlamourMask,
        35
    )),
    e!("chip_fluxspike", 2, true, || chip(Sigil::Fluxspike, 40)),
    e!("chip_dread_static", 3, true, || chip(
        Sigil::DreadStatic,
        40
    )),
    e!("chip_swarm_script", 2, true, || chip(
        Sigil::SwarmScript,
        45
    )),
    e!("chip_conjure_construct", 2, true, || chip(
        Sigil::ConjureConstruct,
        50
    )),
    e!("chip_dislocate", 3, true, || chip(Sigil::Dislocate, 50)),
    e!("chip_null_lance", 3, true, || chip(Sigil::NullLance, 60)),
    e!("chip_overwrite", 3, true, || chip(Sigil::Overwrite, 60)),
    e!("chip_pocket_void", 4, true, || chip(Sigil::PocketVoid, 65)),
    e!("chip_solar_sear", 4, true, || chip(Sigil::SolarSear, 70)),
    // ---- Implants ----
    e!("implant_reflex_weave", 2, true, || implant(
        Implant::ReflexWeave,
        90
    )),
    e!("implant_muscle_lattice", 2, true, || implant(
        Implant::MuscleLattice,
        100
    )),
    e!("implant_dermal_plate", 2, true, || implant(
        Implant::DermalPlate,
        110
    )),
    e!("implant_cortex_lens", 3, true, || implant(
        Implant::CortexLens,
        130
    )),
    e!("implant_pain_governor", 3, true, || implant(
        Implant::PainGovernor,
        120
    )),
    e!("implant_arc_conduit", 3, true, || implant(
        Implant::ArcConduit,
        150
    )),
    e!("implant_hemal_pump", 4, true, || implant(
        Implant::HemalPump,
        140
    )),
    e!("implant_targeting_eye", 4, true, || implant(
        Implant::TargetingEye,
        200
    )),
    // ---- Tools ----
    e!("access_chit", 1, true, || Item::new(
        ItemKind::AccessChit,
        10
    )),
    e!("override_key", 1, true, || Item::new(
        ItemKind::OverrideKey,
        10
    )),
    e!("bypass_rig", 1, true, || Item::new(ItemKind::BypassRig, 10)),
    e!("scout_drone", 1, true, || Item::new(
        ItemKind::ScoutDrone,
        20
    )),
    e!("lumen_lens", 2, true, || Item::new(
        ItemKind::LumenLens { uses: 3 },
        30
    )),
    e!("servo_gauntlets", 3, true, || Item::new(
        ItemKind::ServoGauntlets,
        100
    )),
    e!("phase_soles", 2, true, || Item::new(
        ItemKind::PhaseSoles,
        30
    )),
    e!("focus_tab", 1, true, || Item::new(
        ItemKind::FocusTab { bonus: 1 },
        25
    )),
    e!("deep_focus_tab", 3, false, || Item::new(
        ItemKind::FocusTab { bonus: 2 },
        60
    )),
    e!("rapport_patch", 2, true, || Item::new(
        ItemKind::RapportPatch,
        40
    )),
    e!("second_breath_coil", 4, false, || Item::new(
        ItemKind::SecondBreathCoil,
        150
    )),
    e!("ghostcloak", 3, true, || Item::new(
        ItemKind::Ghostcloak,
        70
    )),
    e!("threat_codex", 3, true, || Item::new(
        ItemKind::ThreatCodex,
        70
    )),
    e!("nutrient_brick", 1, true, || Item::new(
        ItemKind::NutrientBrick,
        5
    )),
    e!("salvage_scrap", 1, false, || Item::labelled(
        ItemKind::Salvage,
        5,
        "Scrap bundle"
    )),
    e!("salvage_relic", 3, false, || Item::labelled(
        ItemKind::Salvage,
        60,
        "Relic fragment"
    )),
    e!("salvage_core", 4, false, || Item::labelled(
        ItemKind::Salvage,
        100,
        "Core cell"
    )),
];

pub fn by_key(key: &str) -> Option<Item> {
    CATALOG.iter().find(|e| e.key == key).map(|e| (e.make)())
}

/// Like [`by_key`] but for static data that has been validated.
pub fn item(key: &str) -> Item {
    by_key(key).unwrap_or_else(|| salvage(5))
}

pub fn salvage(value: u32) -> Item {
    Item::new(ItemKind::Salvage, value)
}

/// Shop-eligible entries.
pub fn shop_stock() -> Vec<Item> {
    CATALOG
        .iter()
        .filter(|e| e.shop)
        .map(|e| (e.make)())
        .collect()
}

fn pool(depth: u32, pred: impl Fn(&Item) -> bool) -> Vec<Item> {
    CATALOG
        .iter()
        .filter(|e| e.tier as u32 <= depth.max(1))
        .map(|e| (e.make)())
        .filter(|i| pred(i))
        .collect()
}

/// Random treasure appropriate to a sector depth.
pub fn random_treasure(rng: &mut Rng, depth: u32) -> Item {
    let p = pool(depth, |_| true);
    p[rng.index(p.len())].clone()
}

pub fn random_matching(rng: &mut Rng, depth: u32, pred: impl Fn(&Item) -> bool) -> Item {
    let p = pool(depth, pred);
    if p.is_empty() {
        random_treasure(rng, depth)
    } else {
        p[rng.index(p.len())].clone()
    }
}

pub fn random_chip(rng: &mut Rng, depth: u32) -> Item {
    random_matching(rng, depth, |i| matches!(i.kind, ItemKind::Chip(_)))
}
pub fn random_stim(rng: &mut Rng, depth: u32) -> Item {
    random_matching(rng, depth, |i| i.is_potion())
}
pub fn random_weapon(rng: &mut Rng, depth: u32) -> Item {
    random_matching(rng, depth, |i| matches!(i.kind, ItemKind::Weapon(_)))
}
pub fn random_implant(rng: &mut Rng, depth: u32) -> Item {
    random_matching(rng, depth, |i| matches!(i.kind, ItemKind::Implant(_)))
}
pub fn random_armor(rng: &mut Rng, depth: u32) -> Item {
    random_matching(rng, depth, |i| matches!(i.kind, ItemKind::Armor { .. }))
}

/// Everyday goods always available.
pub fn ration() -> Item {
    Item::new(ItemKind::NutrientBrick, 5)
}
pub fn chit() -> Item {
    Item::new(ItemKind::AccessChit, 10)
}

/// Starting-kit weapon sampler used by hero creation: `tier` 0..=2 selects die size.
pub fn dice_for_tier(tier: u8) -> Dice {
    Dice::d(4 + 2 * tier.min(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_valid() {
        let mut keys = std::collections::HashSet::new();
        for e in CATALOG {
            assert!(keys.insert(e.key), "duplicate key {}", e.key);
            assert!((1..=5).contains(&e.tier), "{} tier", e.key);
            let it = (e.make)();
            assert!(it.value > 0, "{} has no value", e.key);
            assert!(!it.name().is_empty());
        }
        assert!(
            CATALOG.len() >= 70,
            "catalogue should have at least 70 entries, has {}",
            CATALOG.len()
        );
    }
}
