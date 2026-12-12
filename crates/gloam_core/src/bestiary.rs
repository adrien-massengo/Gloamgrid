//! Monster and boss catalogue: typed data, resolved by the combat engine.
//!
//! Ids are indices into [`MONSTERS`] / [`BOSSES`]. Monsters carry a sector range (`tiers`);
//! bosses belong to exactly one sector (`tier`), two per sector. `validate` tests keep the
//! tables honest.

use crate::rng::Dice;
use serde::{Deserialize, Serialize};

/// Typed special abilities. Each variant is handled at a specific hook in `combat.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Special {
    None,
    /// Harder to hit: DR = 12 + n.
    HardToHit(i8),
    /// Attacks against it use this absolute DR.
    HitDr(i8),
    /// When reduced to 0 HP it makes one last attack.
    LastStrike,
    /// On death, d6 = 1 → it reboots with full HP.
    Reboot,
    /// On a hit: Grit test or d4 toxin damage every round for the rest of the fight.
    Toxin,
    /// At half HP: calls d6 backup units (see `BACKUP_MONSTER`).
    CallBackup,
    /// On a hit: you lose your next attack.
    Entangle,
    /// On a hit: d6 = 1 → contaminated and d4 extra damage.
    Contagion,
    /// Every 2nd round attempts a ritual (4–6) to summon a monster.
    Ritual,
    /// On a hit: d6 = 1 → Static (−1 Focus).
    StaticHit,
    /// Senses nothing visual: +2 to defend against it.
    Sensorless,
    /// On a hit: Grit test or d4 extra damage.
    Rend,
    /// On a hit: Reflex DR10 or d4 extra damage.
    Constrict,
    /// Its attack is defended with Focus.
    DefendWithFocus,
    /// It can be reasoned with (Focus test ends the fight peacefully).
    Negotiable,
    /// On sight: Focus test or −1 to hit for the fight.
    Glitch,
    /// At the start, all heroes test Grit or are deafened.
    Shriek,
    /// On death, d4 = 1 → overloads for d6 to every hero.
    Overload,
    /// On a hit: Grit test or d2 extra burning damage (ignores armor).
    Scorch,
    /// +1 DR to defend against it.
    WeakPoint,
    /// Exploding damage; max damage grants another attack.
    Frenzy,
    /// On a hit: Grit test or lose your next turn.
    Concuss,
    /// At half HP its armor becomes d8.
    Harden,
    /// A fixed-capacity energy shield absorbs the first damage; it recharges each round it is not hit.
    EnergyShield(u8),
    // ---- Boss-grade ----
    /// Hush venom: d4 at the start of each turn until a Grit test is passed.
    HushVenom,
    /// On a hit: Grit DR12 or d6 extra damage.
    Corrosive,
    /// Whenever damaged, d4 coolant splashes — Reflex test each or d4 damage.
    CoolantSplash,
    /// Defended with Grit; summons d4 hex-drones at half HP.
    Hexcast,
    /// Easier to hit (DR11) but vents scalding gas (Reflex or d6, ignores armor) when damaged.
    Venting,
    /// Out of phase: armor d20, free escape.
    Phased,
    /// The attack sweeps up to 4 targets.
    Sweep,
    /// Heals by the damage it deals.
    Siphon,
    /// Every other turn: a beam sweep of 2d6; Grit or armor burns away.
    Beamsweep,
}

/// Broad nature of a monster; contacts ask for trophies by tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tag {
    Machine,
    Spirit,
    Flesh,
    Swarm,
    Hushborn,
}

impl Tag {
    pub fn name(self) -> &'static str {
        match self {
            Tag::Machine => "machine core",
            Tag::Spirit => "spirit trace",
            Tag::Flesh => "flesh sample",
            Tag::Swarm => "swarm sample",
            Tag::Hushborn => "Hushborn relic",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MonsterDef {
    pub name: &'static str,
    pub quantity: Dice,
    pub hp: i32,
    pub armor_name: &'static str,
    pub armor: Option<Dice>,
    pub attack: &'static str,
    pub damage: Dice,
    pub special: Special,
    pub tag: Tag,
    /// Sector range (inclusive) in which it appears.
    pub tiers: (u8, u8),
    pub description: &'static str,
    pub special_text: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct BossDef {
    pub name: &'static str,
    /// The sector this boss guards (1..=5).
    pub tier: u8,
    pub hp: i32,
    pub armor_name: &'static str,
    pub armor: Option<Dice>,
    pub attack: &'static str,
    pub damage: Dice,
    pub special: Special,
    pub description: &'static str,
    pub special_text: &'static str,
}

pub(crate) const fn d(s: u8) -> Dice {
    Dice::d(s)
}
pub(crate) const ONE: Dice = Dice::d(1);

macro_rules! m {
    ($name:expr, $q:expr, $hp:expr, $an:expr, $ar:expr, $atk:expr, $dmg:expr, $sp:expr, $tag:expr, $tiers:expr, $desc:expr, $st:expr) => {
        MonsterDef {
            name: $name,
            quantity: $q,
            hp: $hp,
            armor_name: $an,
            armor: $ar,
            attack: $atk,
            damage: $dmg,
            special: $sp,
            tag: $tag,
            tiers: $tiers,
            description: $desc,
            special_text: $st,
        }
    };
}

macro_rules! b {
    ($name:expr, $tier:expr, $hp:expr, $an:expr, $ar:expr, $atk:expr, $dmg:expr, $sp:expr, $desc:expr, $st:expr) => {
        BossDef {
            name: $name,
            tier: $tier,
            hp: $hp,
            armor_name: $an,
            armor: $ar,
            attack: $atk,
            damage: $dmg,
            special: $sp,
            description: $desc,
            special_text: $st,
        }
    };
}

/// The monster that `Special::CallBackup` summons (by id).
pub const BACKUP_MONSTER: u8 = 7;

pub static MONSTERS: &[MonsterDef] = &[
    // ---- Sector 1 (tiers 1-2) ----
    m!(
        "Drain Rat Swarm",
        d(4),
        3,
        "None",
        None,
        "Gnaw",
        d(4),
        Special::Toxin,
        Tag::Swarm,
        (1, 2),
        "A boiling carpet of sewer rats pours from a broken grate, eyes glinting in the sodium light. They move as one animal and reek of wet rot.",
        "On a hit: Grit test or toxin, costing d4 HP at the end of every round."
    ),
    m!(
        "Sluice Leech",
        ONE,
        6,
        "Slick hide",
        Some(d(2)),
        "Suction bite",
        d(4),
        Special::Constrict,
        Tag::Flesh,
        (1, 2),
        "A yard-long leech hangs from a broken sluice gate, its mouth a ring of wet teeth. It rolls out of the murk without a ripple.",
        "On a hit: Reflex DR 10 or d4 smothering damage."
    ),
    m!(
        "Gutter Wraith",
        ONE,
        5,
        "None",
        None,
        "Drowned touch",
        d(4),
        Special::Sensorless,
        Tag::Spirit,
        (1, 2),
        "A grey shape of runoff that has forgotten its street, drifting along the gutters and humming to nothing. It has no eyes to see you with.",
        "Senses nothing visual: heroes get +2 to dodge its attacks."
    ),
    m!(
        "Scrapper Kid",
        ONE,
        4,
        "Tire-tread jacket",
        Some(d(2)),
        "Rebar swing",
        d(6),
        Special::Concuss,
        Tag::Flesh,
        (1, 2),
        "A scavenger barely old enough to carry a fuel can, swinging a bent rebar bat with a gang boss's swagger. Their breath reeks of solvent.",
        "On a hit: Grit test or stunned, losing the next turn."
    ),
    m!(
        "Pipe Eel",
        ONE,
        7,
        "None",
        None,
        "Coil slam",
        d(6),
        Special::Entangle,
        Tag::Flesh,
        (1, 2),
        "A muscled eel as long as a bus shoves out of a flooded pipe and slams its coils into anything that splashes. Its scales are the colour of old brass.",
        "On a hit: the hero is wrapped up and loses their next attack."
    ),
    m!(
        "Lampfly Cloud",
        d(6),
        2,
        "None",
        None,
        "Dazzle sting",
        d(4),
        Special::Glitch,
        Tag::Swarm,
        (1, 2),
        "A cloud of bioluminescent lampflies boils out of a dead streetlamp, strobing until eyes water.",
        "On sight: Focus test or -1 to hit for the fight."
    ),
    m!(
        "Rust Mite Brood",
        d(5),
        2,
        "Crust",
        Some(d(2)),
        "Swarm bite",
        d(4),
        Special::HardToHit(1),
        Tag::Swarm,
        (1, 2),
        "Armoured mites the size of coins crawl over the pipes in a rust-coloured tide, pitting every surface they touch. Hitting one is like hitting smoke.",
        "Harder to hit: attacks need DR 13 to land."
    ),
    m!(
        "Wardhound Drone",
        ONE,
        6,
        "Plating",
        Some(d(2)),
        "Bark-jaw",
        d(6),
        Special::Shriek,
        Tag::Machine,
        (1, 2),
        "A stray guard hound of bolted-together steel, its speaker grille screaming a siren bark at everything that moves.",
        "At the start of the fight, all heroes test Grit or are deafened."
    ),
    // ---- Sector 2 (tiers 2-3) ----
    m!(
        "Slag Crawler",
        d(4),
        7,
        "Slag crust",
        Some(d(2)),
        "Molten spit",
        d(6),
        Special::Scorch,
        Tag::Flesh,
        (2, 3),
        "A sluggish thing of cooled slag that wakes orange at the seams and drags a trail of glowing rubble across the foundry floor.",
        "On a hit: Grit test or d2 burning damage."
    ),
    m!(
        "Conveyor Wight",
        ONE,
        8,
        "None",
        None,
        "Belt hook",
        d(6),
        Special::Reboot,
        Tag::Spirit,
        (2, 3),
        "The ghost of a conveyor line, its phantom belt still clanking under the dead smelter roof, reforming from ash whenever it is struck down.",
        "On death: a d6 roll of 1 reboots it with full HP."
    ),
    m!(
        "Cinderbat",
        d(6),
        5,
        "None",
        None,
        "Ember bite",
        d(6),
        Special::Frenzy,
        Tag::Flesh,
        (2, 3),
        "Soot-black bats with coal-red eyes flap out of the rafters in a flock, scattering sparks from their wings.",
        "Exploding damage: a maximum roll grants it another attack."
    ),
    m!(
        "Chainhand Brute",
        ONE,
        10,
        "Chain harness",
        Some(d(4)),
        "Chain flail",
        d(6),
        Special::Rend,
        Tag::Flesh,
        (2, 3),
        "A hulking foundry worker whose forearms were replaced with hooked chain-drives, wrapping heavy cable around anyone who blocks the line.",
        "On a hit: Grit test or d4 extra damage from the tearing chain."
    ),
    m!(
        "Welder Drone",
        ONE,
        7,
        "Plating",
        Some(d(2)),
        "Torch arm",
        d(6),
        Special::LastStrike,
        Tag::Machine,
        (2, 3),
        "A repair drone with a welding torch for an arm and a cracked visor that flickers blue. It keeps working even after its power cell is breached.",
        "When reduced to 0 HP it makes one last attack."
    ),
    m!(
        "Furnace Imp",
        ONE,
        6,
        "None",
        None,
        "Coal claw",
        d(6),
        Special::Ritual,
        Tag::Spirit,
        (2, 3),
        "A knot of ember and ash wearing the shape of a grinning child, it squats on a cold furnace muttering the names of things it wants.",
        "Every second round it attempts a ritual (4+ on a d6) to summon another monster."
    ),
    m!(
        "Ingot Golem",
        ONE,
        10,
        "Ingot shell",
        Some(d(4)),
        "Slab fist",
        d(6),
        Special::Harden,
        Tag::Machine,
        (2, 3),
        "A walking pile of cast iron ingots held together by rust and stubbornness, its joints grinding like a foundry crane.",
        "At half HP its armor hardens to d8."
    ),
    m!(
        "Overseer Husk",
        ONE,
        9,
        "Foreman's coat",
        Some(d(2)),
        "Wire whip",
        d(6),
        Special::CallBackup,
        Tag::Hushborn,
        (2, 3),
        "A foreman's body hollowed out and strung with humming copper, still wearing a clipboard and a whistle the Hush keeps blowing.",
        "At half HP it calls up d6 Wardhound Drones to drop in."
    ),
    // ---- Sector 3 (tiers 3-4) ----
    m!(
        "Sentry Turret",
        ONE,
        12,
        "Turret plate",
        Some(d(4)),
        "Rivet burst",
        d(8),
        Special::EnergyShield(6),
        Tag::Machine,
        (3, 4),
        "A ceiling-mounted gun nest on a swivel arm, its barrels still rotating for targets that left years ago.",
        "A 6-point energy shield absorbs the first damage it takes and recharges each round it is not hit."
    ),
    m!(
        "Redaction Specter",
        ONE,
        9,
        "None",
        None,
        "Erasing touch",
        d(6),
        Special::Sensorless,
        Tag::Spirit,
        (3, 4),
        "A ghostly clerk in a grey suit, its face smeared out by a censor's pen, who tries to erase whoever it passes.",
        "Senses nothing visual: heroes get +2 to dodge its attacks."
    ),
    m!(
        "Vat Reject",
        d(4),
        9,
        "Gel skin",
        Some(d(2)),
        "Slimy lunge",
        d(8),
        Special::Contagion,
        Tag::Flesh,
        (3, 4),
        "A failed clone grown in a sealed vat, all wet pink skin and too many joints, bursting out of its tank in a stinking mob.",
        "On a hit: 1 in 6 chance of contamination, plus d4 damage."
    ),
    m!(
        "Cable Weaver",
        ONE,
        10,
        "Cable sheath",
        Some(d(2)),
        "Garrote cable",
        d(6),
        Special::Entangle,
        Tag::Machine,
        (3, 4),
        "A spider-shaped maintenance rig that spins fresh cable from its abdomen and loops it between the racks to snare intruders.",
        "On a hit: the hero is wrapped in cable and loses their next attack."
    ),
    m!(
        "Lockstep Guard",
        d(4),
        9,
        "Riot shield",
        Some(d(4)),
        "Baton drill",
        d(6),
        Special::WeakPoint,
        Tag::Machine,
        (3, 4),
        "Matching security automata that march in perfect step, shoulder to shoulder, shields locked and visors blank.",
        "Heroes need DR 13 to dodge its attacks."
    ),
    m!(
        "Archivist Automaton",
        ONE,
        11,
        "Ledger plate",
        Some(d(4)),
        "Stylus stab",
        d(8),
        Special::Overload,
        Tag::Machine,
        (3, 4),
        "A filing robot with a dozen ink-tipped arms, reciting catalogue numbers as it writes its own errors into your records.",
        "On death: a 1 in 4 chance it overloads for d6 damage to every hero."
    ),
    m!(
        "Whisper Terminal",
        ONE,
        8,
        "None",
        None,
        "Murmur lash",
        d(6),
        Special::Glitch,
        Tag::Hushborn,
        (3, 4),
        "A wall terminal that has learned to whisper in your own voice, its cables trailing across the floor like the roots of a tree.",
        "On sight: Focus test or -1 to hit for the fight."
    ),
    m!(
        "Glitch Hound",
        ONE,
        10,
        "Mesh coat",
        Some(d(2)),
        "Static bite",
        d(8),
        Special::HitDr(13),
        Tag::Machine,
        (3, 4),
        "A hunting drone shaped like a hound, its body flickering in and out of the frame so that every strike goes wide.",
        "Attacks against it need DR 13 to land."
    ),
    // ---- Sector 4 (tiers 4-5) ----
    m!(
        "Glass Acolyte",
        ONE,
        13,
        "None",
        None,
        "Prism lance",
        d(8),
        Special::StaticHit,
        Tag::Spirit,
        (4, 5),
        "A devotee of the Lattice whose robes were fused to crystal, walking in silence with a shard of light for a spear.",
        "On a hit: 1 in 6 chance the hero gains Static (-1 Focus)."
    ),
    m!(
        "Conduit Serpent",
        ONE,
        16,
        "Conduit scales",
        Some(d(4)),
        "Arc-coil strike",
        d(8),
        Special::Constrict,
        Tag::Flesh,
        (4, 5),
        "A serpent of braided copper and living muscle that coils through the cathedral's ruined conduits, crackling with stored lumen.",
        "On a hit: Reflex DR 10 or d4 smothering damage."
    ),
    m!(
        "Rune Sentinel",
        ONE,
        15,
        "Rune plate",
        Some(d(6)),
        "Glyph slam",
        d(8),
        Special::Harden,
        Tag::Machine,
        (4, 5),
        "A tall guardian of violet metal etched with burning sigils, standing motionless between the pillars until someone steps too close.",
        "At half HP its armor hardens to d8."
    ),
    m!(
        "Choir Drone",
        d(4),
        12,
        "None",
        None,
        "Hymn needle",
        d(6),
        Special::Shriek,
        Tag::Machine,
        (4, 5),
        "A round drone that sings in perfect harmony with its brothers, each one an unstoppable chorus of high, painful notes.",
        "At the start of the fight, all heroes test Grit or are deafened."
    ),
    m!(
        "Gloam Moth",
        d(4),
        12,
        "None",
        None,
        "Dust wing",
        d(4),
        Special::None,
        Tag::Swarm,
        (4, 5),
        "Pale moths the size of hands drift through the cathedral's light-shafts, shedding a glowing powder that sticks to skin.",
        "—"
    ),
    m!(
        "Votive Construct",
        ONE,
        14,
        "Votive shell",
        Some(d(4)),
        "Candle blade",
        d(8),
        Special::Ritual,
        Tag::Machine,
        (4, 5),
        "A pilgrim-shaped frame of wax-coated brass, carrying a ring of candles that burn without flame and never go out.",
        "Every second round it attempts a ritual (4+ on a d6) to summon another monster."
    ),
    m!(
        "Hollow Pilgrim",
        ONE,
        14,
        "Rust robe",
        Some(d(2)),
        "Crooked staff",
        d(8),
        Special::Negotiable,
        Tag::Hushborn,
        (4, 5),
        "A walking husk in a rust-stained robe, still clutching the vows it made before the Hush emptied it.",
        "A Focus test ends the fight peacefully."
    ),
    m!(
        "Lumen Leech",
        ONE,
        15,
        "Lumen-slick hide",
        Some(d(4)),
        "Drain bite",
        d(8),
        Special::Contagion,
        Tag::Flesh,
        (4, 5),
        "A glowing leech as big as a carriage, fattened on stolen lumen from the cathedral's fonts, its skin pulsing with borrowed light.",
        "On a hit: 1 in 6 chance of contamination, plus d4 damage."
    ),
    // ---- Sector 5 (tiers 4-5) ----
    m!(
        "Hushborn Thrall",
        ONE,
        18,
        "Hush-bound mail",
        Some(d(6)),
        "Hooked grasp",
        d(10),
        Special::HushVenom,
        Tag::Hushborn,
        (4, 5),
        "A former Delver wearing the Hush like a second skin, eyes gone black and voice a chorus, reaching with hooks that still remember their old grip.",
        "On a hit: Grit test or envenomed (d4 now, and d4 at the start of each turn until a Grit test is passed)."
    ),
    m!(
        "Echo Double",
        ONE,
        16,
        "None",
        None,
        "Mirror strike",
        d(8),
        Special::DefendWithFocus,
        Tag::Spirit,
        (4, 5),
        "A copy of a Delver built from their own memories, moving half a beat behind them and striking with their own habits.",
        "Its attacks are defended with Focus rather than Reflex."
    ),
    m!(
        "Marrow Engine",
        ONE,
        22,
        "Marrow casing",
        Some(d(6)),
        "Piston crush",
        d(10),
        Special::CoolantSplash,
        Tag::Machine,
        (4, 5),
        "A deep-drill engine built around a bone-white marrow core, its pistons pounding the Heartwell's walls in a sick rhythm.",
        "Each time it is damaged, d4 coolant bubbles burst: Reflex DR 12 each or d4 acid damage."
    ),
    m!(
        "Static Maw",
        ONE,
        20,
        "None",
        None,
        "Snapping static",
        d(8),
        Special::StaticHit,
        Tag::Hushborn,
        (4, 5),
        "A mouth of crackling static set into a wall of dead screens, feeding on every bit of signal a Delver carries.",
        "On a hit: 1 in 6 chance the hero gains Static (-1 Focus)."
    ),
];

pub static BOSSES: &[BossDef] = &[
    // ---- Sector 1 ----
    b!(
        "Brineheart the Sump Mother",
        1,
        14,
        "Sump-mantle",
        Some(d(4)),
        "Drowning tide",
        d(8),
        Special::Siphon,
        "A bloated mass of drain-water and scavenged bones fills the cistern, with a pale face surfacing in its heart to sing lullabies to the rats.",
        "Heals by the damage it deals to heroes."
    ),
    b!(
        "Tollkeeper Nine",
        1,
        16,
        "Enforcer plate",
        Some(d(6)),
        "Toll baton",
        d(8),
        Special::Harden,
        "A Concord enforcement frame on tank treads, its visor lit with a polite warning in four languages, stopping every Delver at the sluice gate.",
        "At half HP its armor hardens to d8."
    ),
    // ---- Sector 2 ----
    b!(
        "Cornelius Vatch the Slag Baron",
        2,
        18,
        "Slag-iron coat",
        Some(d(6)),
        "Ladle flail",
        d(8),
        Special::Venting,
        "A foundry magnate fused to a smelter throne, wrapped in a coat sewn from furnace iron and breathing out the fumes of a dead industry.",
        "Easier to hit (DR 11), but each time it is damaged it vents scalding bile: Reflex or d6 damage."
    ),
    b!(
        "The Mothergear",
        2,
        20,
        "Gear cage",
        Some(d(6)),
        "Tooth flail",
        d(8),
        Special::Beamsweep,
        "A mother-clock of counter-rotating gears the size of a chapel, its eye-sockets burning blue whenever the conveyors fall silent.",
        "Every second round its eye-flames sweep one hero for 2d6; a failed Grit test burns off their armor."
    ),
    // ---- Sector 3 ----
    b!(
        "INDEX the Archivist",
        3,
        22,
        "Index-vault shell",
        Some(d(6)),
        "Filing lash",
        d(10),
        Special::EnergyShield(10),
        "A sealed Concord archive-mind of card-catalogue drawers and stacked lenses, filing every intruder under redacted.",
        "A 10-point shield absorbs the first damage it takes, recharging each round it goes unhit."
    ),
    b!(
        "Doctor Sable Quill",
        3,
        22,
        "Surgical apron",
        Some(d(4)),
        "Scalpel hand",
        d(10),
        Special::Corrosive,
        "A vat-surgeon in a dripping coat, grafting Hushborn tissue onto patients who never signed anything, humming a hymn while her hands work.",
        "On a hit: Grit DR 12 or d6 extra damage from the filthy wound."
    ),
    // ---- Sector 4 ----
    b!(
        "Sister Lumen-of-Glass",
        4,
        26,
        "Prism shroud",
        Some(d(6)),
        "Shard barrage",
        d(10),
        Special::Hexcast,
        "A Lattice-cloistered mage whose body has been cut into faceted glass, hanging in a cathedral of light and speaking in the voices of every Delver she has buried.",
        "Defended with Grit. At half HP she tears the air open and summons d4 hex-drones."
    ),
    b!(
        "The Eternal Choir",
        4,
        26,
        "Bell-brass",
        Some(d(6)),
        "Chant flail",
        d(10),
        Special::Sweep,
        "A ring of bell-throated machines sings one endless hymn across the cathedral nave, whirling spiked chant-flails that cut across everyone in reach.",
        "Its flail attack sweeps up to four targets at once."
    ),
    // ---- Sector 5 ----
    b!(
        "Warden-General Ravenna Holt",
        5,
        28,
        "Concord plate",
        Some(d(8)),
        "Suppression volley",
        d(10),
        Special::CallBackup,
        "The Concord's last line on the Grid, a stone-faced warden in full ceramic plate who dispatches squads with clipped hand signals and a rifle that never misses what it aims at.",
        "At half HP she calls up d6 Wardhound Drones to drop in."
    ),
    b!(
        "The Hush Incarnate",
        5,
        30,
        "Phase skin",
        Some(d(20)),
        "Borrowed hands",
        d(12),
        Special::Phased,
        "The Hush wearing a body of humming lattice and borrowed faces, phasing in and out of the Heartwell's light and speaking with the voice of your own kin.",
        "Out of phase: armor d20, and it can slip out of any fight for free."
    ),
];

pub fn monster(id: u8) -> Option<&'static MonsterDef> {
    MONSTERS.get(id as usize)
}

pub fn boss(id: u8) -> Option<&'static BossDef> {
    BOSSES.get(id as usize)
}

/// Bosses guarding a sector, as ids.
pub fn bosses_for(tier: u8) -> Vec<u8> {
    BOSSES
        .iter()
        .enumerate()
        .filter(|(_, b)| b.tier == tier)
        .map(|(i, _)| i as u8)
        .collect()
}

/// A random monster id valid for the sector depth.
pub fn random_monster(rng: &mut crate::rng::Rng, depth: u32) -> u8 {
    let ok: Vec<u8> = MONSTERS
        .iter()
        .enumerate()
        .filter(|(_, m)| m.tiers.0 as u32 <= depth && depth <= m.tiers.1 as u32)
        .map(|(i, _)| i as u8)
        .collect();
    if ok.is_empty() {
        rng.index(MONSTERS.len()) as u8
    } else {
        ok[rng.index(ok.len())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_complete() {
        assert!(
            MONSTERS.len() >= 36,
            "need 36 monsters, have {}",
            MONSTERS.len()
        );
        assert_eq!(BOSSES.len(), 10, "need 10 bosses");
        for t in 1..=5u8 {
            assert_eq!(bosses_for(t).len(), 2, "two bosses per sector (sector {t})");
        }
        for depth in 1..=5u32 {
            let n = MONSTERS
                .iter()
                .filter(|m| m.tiers.0 as u32 <= depth && depth <= m.tiers.1 as u32)
                .count();
            assert!(n >= 8, "sector {depth} has only {n} monsters");
        }
        assert!(monster(BACKUP_MONSTER).is_some());
        let mut names = std::collections::HashSet::new();
        for m in MONSTERS {
            assert!(names.insert(m.name), "duplicate monster {}", m.name);
            assert!(m.hp > 0 && !m.description.is_empty() && !m.special_text.is_empty());
            assert!(m.tiers.0 >= 1 && m.tiers.1 <= 5 && m.tiers.0 <= m.tiers.1);
        }
        for b in BOSSES {
            assert!(names.insert(b.name), "duplicate boss {}", b.name);
            assert!(b.hp > 0 && !b.description.is_empty());
        }
    }
}
