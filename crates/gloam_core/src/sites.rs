//! Sites: scripted rooms (hazards, shrines, caches, fights, puzzles). Pure data; see `scenario.rs`.
//!
//! Mix: 8 sites per sector (tiers `(n, n)`), each sector themed to its ground. Monster ids and
//! catalogue keys follow the binding ID map in `docs/CONTENT_GUIDE.md`. Facts used here are in
//! the site range 100..=139 (Rustchoir 100, Concord 110-111, Wickless 120-122, Hush 130,
//! Pale Ledger 135-136).

use crate::bestiary::{Special, Tag};
use crate::game::Tone;
use crate::hero::{CompanionKind, Condition};
use crate::rng::Dice;
use crate::scenario::*;
use crate::stats::Ability;

pub static SITES: &[Scenario] = &[
    // ===================================================================================
    // Sector 1 — Sump Terraces: flooded drains, scavenger camps, vermin, one sump mother.
    // ===================================================================================
    Scenario {
        name: "Flooded Culvert",
        sub: "Trap",
        desc: "Knee-deep black water fills a collapsed culvert, and something under the surface is feeding.",
        effect: "On entry, each hero wades through: Reflex DR 11 or take d6 damage.",
        tiers: (1, 1),
        enter: &[
            Eff::Test {
                who: Who::All,
                ab: Ability::Reflex,
                dr: 11,
                pass: &[Eff::Log(
                    Tone::Good,
                    "You keep your feet on the slick stones.",
                )],
                fail: &[
                    Eff::Log(Tone::Bad, "The current takes your legs."),
                    Eff::Hurt(Who::Ctx, Dice::d(6)),
                ],
            },
            Eff::Resolve,
        ],
        options: &[],
        afters: &[],
    },
    Scenario {
        name: "Sodium Lamp Shrine",
        sub: "Shrine",
        desc: "A cage of sodium lamps hangs over a dry font, humming like a choir that has forgotten the words.",
        effect: "Once: warm in the glow (party heals d6, site spent), or the leader tests Focus DR 11 for +1 Focus, failing for d4 damage (site spent).",
        tiers: (1, 1),
        enter: &[],
        options: &[
            Opt {
                label: "Warm your hands in the glow",
                hint: "Party heals d6. The shrine is spent.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Heal(Who::All, Dice::d(6)), Eff::Resolve],
            },
            Opt {
                label: "Stare into the lamps",
                hint: "Focus DR 11: gain 1 Focus, or take d4 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Test {
                        who: Who::Leader,
                        ab: Ability::Focus,
                        dr: 11,
                        pass: &[
                            Eff::Stat(Who::Ctx, Ability::Focus, 1),
                            Eff::Log(Tone::Story, "The light reads you back."),
                        ],
                        fail: &[Eff::Hurt(Who::Ctx, Dice::d(4))],
                    },
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Rust Mite Nest",
        sub: "Trap",
        desc: "A mound of rust-coloured silt crawls at the edges, and the mites are eager to get under the armour.",
        effect: "On entry, the leader tests Grit DR 12 or becomes Contaminated. Option: scrape the nest for salvage (site spent).",
        tiers: (1, 1),
        enter: &[Eff::Test {
            who: Who::Leader,
            ab: Ability::Grit,
            dr: 12,
            pass: &[Eff::Log(Tone::Good, "You pinch the mites off one by one.")],
            fail: &[
                Eff::Log(Tone::Bad, "They are inside the seams now."),
                Eff::Cond(Who::Ctx, Condition::Contaminated),
            ],
        }],
        options: &[Opt {
            label: "Scrape the nest for salvage",
            hint: "Take a salvage scrap. The nest is spent.",
            req: &[],
            once: Once::Tile,
            eff: &[Eff::Give("salvage_scrap"), Eff::Resolve],
        }],
        afters: &[],
    },
    Scenario {
        name: "Scavenger Camp",
        sub: "Ambush",
        desc: "Canvas tents sag over a drain mouth, and the camp's dogs stop barking the moment you are seen.",
        effect: "Creep through and fight a rat swarm and a sluice leech (won: scrip, site spent). Or bribe the headman: Focus DR 12, pass for salvage, fail for the same fight with a leech.",
        tiers: (1, 1),
        enter: &[],
        options: &[
            Opt {
                label: "Creep through the camp",
                hint: "A rat swarm and a sluice leech. Win and the camp's stash is yours.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Fight {
                    foes: &[FoeSpec::Group(0), FoeSpec::Monster(1)],
                    after: 0,
                }],
            },
            Opt {
                label: "Bribe the headman",
                hint: "15 scrip. Focus DR 12 for salvage, or the camp attacks.",
                req: &[Req::Scrip(15)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(15),
                    Eff::Test {
                        who: Who::Leader,
                        ab: Ability::Focus,
                        dr: 12,
                        pass: &[
                            Eff::Log(Tone::Good, "The headman waves you past the dogs."),
                            Eff::Give("salvage_scrap"),
                            Eff::Resolve,
                        ],
                        fail: &[
                            Eff::Log(Tone::Bad, "He pockets the scrip and whistles the dogs."),
                            Eff::Fight {
                                foes: &[FoeSpec::Monster(1)],
                                after: 0,
                            },
                        ],
                    },
                ],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(2, 10)),
            Eff::Log(Tone::Loot, "The camp's savings spill from a rusted tin."),
            Eff::Resolve,
        ]],
    },
    Scenario {
        name: "Sluice Valves",
        sub: "Puzzle",
        desc: "Three valves guard the sluice gate: one painted red, one green, and one brass gone black with age.",
        effect: "Turn the red valve, then the green, then open the sluice for a rivet slinger. Wrenching the black valve is a Brawn DR 12 gamble: pass for scrip and the next stage, fail for d6 damage.",
        tiers: (1, 1),
        enter: &[],
        options: &[
            Opt {
                label: "Turn the red valve",
                hint: "The first step of the sequence.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Good, "The red wheel grinds open."),
                    Eff::Stage(1),
                ],
            },
            Opt {
                label: "Turn the green valve",
                hint: "The second step. Water drops a level.",
                req: &[Req::Stage(1)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Good, "Green. The silt sinks beneath the grate."),
                    Eff::Stage(2),
                ],
            },
            Opt {
                label: "Open the sluice",
                hint: "A rivet slinger lies in the silt.",
                req: &[Req::Stage(2)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Loot, "A slinger, still greased, sits in the silt."),
                    Eff::Give("rivet_slinger"),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Wrench the black valve",
                hint: "Brawn DR 12. Pass for scrip and stage 1, fail for d6 damage.",
                req: &[Req::StageBelow(2)],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Brawn,
                    dr: 12,
                    pass: &[
                        Eff::Log(Tone::Good, "The black valve gives. Scrip rattles out."),
                        Eff::Scrip(Dice::nd(1, 20)),
                        Eff::Stage(1),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The wheel snaps back into your wrist."),
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Brineheart's Bell",
        sub: "Boss",
        desc: "A rusted bell hangs over the sump mouth, its rope wet with something that is not water.",
        effect: "Ring the bell to wake Brineheart the Sump Mother for a boss fight. Or siphon the brass: Reflex DR 12 for a stim and the site spent, failing for d4 damage.",
        tiers: (1, 1),
        enter: &[],
        options: &[
            Opt {
                label: "Ring the sump bell",
                hint: "Summons Brineheart the Sump Mother. There is no retreat from this fight.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Danger, "The water stands up and listens."),
                    Eff::Boss(0),
                ],
            },
            Opt {
                label: "Siphon the bell's brass",
                hint: "Reflex DR 12: a random stim, or d4 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 12,
                    pass: &[
                        Eff::Log(Tone::Good, "You work the brass free of the rope."),
                        Eff::GivePool(Pool::Stim),
                        Eff::Resolve,
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The rope lashes out."),
                        Eff::Hurt(Who::Ctx, Dice::d(4)),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Rustchoir Drain Chapel",
        sub: "Faction",
        desc: "Scrap-priests have strung tin pipes across a drain vault, and they hum in a key that makes the water still.",
        effect: "Hear the tin choir: party heals d4 (sets Rustchoir favour). Or pay 10 scrip for +1 Luck to the leader, site spent.",
        tiers: (1, 1),
        enter: &[],
        options: &[
            Opt {
                label: "Hear the tin choir",
                hint: "Party heals d4. The Rustchoir notes your name.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Heal(Who::All, Dice::d(4)),
                    Eff::Log(Tone::Story, "A priest scratches your name onto a pipe."),
                    Eff::Fact(100),
                ],
            },
            Opt {
                label: "Leave a scrap offering",
                hint: "10 scrip. +1 Luck to the leader. The chapel is spent.",
                req: &[Req::Scrip(10)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(10),
                    Eff::Luck(Who::Leader, 1),
                    Eff::Fact(100),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Pump Four Alcove",
        sub: "Vending",
        desc: "A dead pump house has been turned into a vending alcove, its shutters bolted and its till still warm.",
        effect: "Browse the vending stock: stims, a shiv, a padded coat, an access chit, plus one random item. Repeatable.",
        tiers: (1, 1),
        enter: &[],
        options: &[Opt {
            label: "Browse the vending alcove",
            hint: "Stock is limited and the vendor is not patient.",
            req: &[],
            once: Once::Never,
            eff: &[Eff::Shop {
                stock: &[
                    "patch_stim",
                    "mend_stim",
                    "shiv",
                    "padded_coat",
                    "access_chit",
                ],
                random: 1,
                buys: true,
                rate: 50,
            }],
        }],
        afters: &[],
    },
    // ===================================================================================
    // Sector 2 — Foundry Veins: dead smelters, conveyors, slag, one slag baron.
    // ===================================================================================
    Scenario {
        name: "Slag Pour Gallery",
        sub: "Trap",
        desc: "A catwalk runs above a dead slag channel, and the crust still breathes heat through the grating.",
        effect: "On entry, each hero crosses: Grit DR 12 or take d8 damage.",
        tiers: (2, 2),
        enter: &[
            Eff::Test {
                who: Who::All,
                ab: Ability::Grit,
                dr: 12,
                pass: &[Eff::Log(
                    Tone::Good,
                    "You hold your breath through the glow.",
                )],
                fail: &[
                    Eff::Log(Tone::Bad, "Molten spit catches your sleeve."),
                    Eff::Hurt(Who::Ctx, Dice::d(8)),
                ],
            },
            Eff::Resolve,
        ],
        options: &[],
        afters: &[],
    },
    Scenario {
        name: "Ember Pit Shrine",
        sub: "Shrine",
        desc: "Someone long ago built a shrine over an ember pit, and the ash still glows at the bottom like an open eye.",
        effect: "Once: dip a hand (leader heals d6 and gains Brawn boost for 3 rounds, site spent), or pay 20 scrip to fully heal the party (site spent).",
        tiers: (2, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Dip a hand in the pit",
                hint: "Leader heals d6 and gains a combat Brawn boost.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Heal(Who::Leader, Dice::d(6)),
                    Eff::Cond(
                        Who::Leader,
                        Condition::Boost {
                            ability: Ability::Brawn,
                            rounds: 3,
                        },
                    ),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Quench the pit with scrip",
                hint: "20 scrip. Party restored to full health.",
                req: &[Req::Scrip(20)],
                once: Once::Tile,
                eff: &[Eff::Pay(20), Eff::HealFull(Who::All), Eff::Resolve],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Cracked Crucible",
        sub: "Gamble",
        desc: "A crucible split in half still holds a sealed cache, and nobody has agreed on whether it is safe to open.",
        effect: "Crack it open: roll d6. 1-2 the leader takes d6 and the slag spills; 3-4 scrip; 5-6 a random weapon. Site spent.",
        tiers: (2, 2),
        enter: &[],
        options: &[Opt {
            label: "Crack the crucible open",
            hint: "A d6 gamble between damage, scrip and a weapon.",
            req: &[],
            once: Once::Tile,
            eff: &[
                Eff::Roll {
                    die: 6,
                    rows: &[
                        (
                            2,
                            &[
                                Eff::Log(Tone::Bad, "Slag floods the cache."),
                                Eff::Hurt(Who::Leader, Dice::d(6)),
                            ],
                        ),
                        (
                            4,
                            &[
                                Eff::Log(Tone::Loot, "Cooled ingots, worth their weight in scrip."),
                                Eff::Scrip(Dice::nd(1, 20)),
                            ],
                        ),
                        (
                            6,
                            &[
                                Eff::Log(Tone::Loot, "A weapon, still warm from the forge."),
                                Eff::GivePool(Pool::Weapon),
                            ],
                        ),
                    ],
                },
                Eff::Resolve,
            ],
        }],
        afters: &[],
    },
    Scenario {
        name: "Conveyor Ambush",
        sub: "Ambush",
        desc: "A dead conveyor loops through the dark, and things have been riding it between the rollers.",
        effect: "Walk the belt: fight slag crawlers and a conveyor wight, and an ember scavenger. Or hold the stop lever: Reflex DR 11 to slip away; fail and the wight attacks alone.",
        tiers: (2, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Walk the belt",
                hint: "Slag crawlers, a conveyor wight and an ember scavenger.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Fight {
                    foes: &[
                        FoeSpec::Group(8),
                        FoeSpec::Monster(9),
                        FoeSpec::Custom {
                            name: "Ember Scavenger",
                            hp: 7,
                            armor: 6,
                            attack: "Hook",
                            dmg: Dice::d(6),
                            special: Special::Frenzy,
                        },
                    ],
                    after: 0,
                }],
            },
            Opt {
                label: "Hold the stop lever",
                hint: "Reflex DR 11 to slip free, or fight the wight alone.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 11,
                    pass: &[
                        Eff::Log(Tone::Good, "You stop the belt and slip into the gap."),
                        Eff::Resolve,
                    ],
                    fail: &[Eff::Fight {
                        foes: &[FoeSpec::Monster(9)],
                        after: 0,
                    }],
                }],
            },
        ],
        afters: &[&[Eff::Scrip(Dice::nd(1, 15)), Eff::Resolve]],
    },
    Scenario {
        name: "Slag Baron's Gantry",
        sub: "Boss",
        desc: "A gantry crane hangs over the furnace floor, and the Slag Baron's cough rolls up the girders like thunder.",
        effect: "Sound the furnace claxon to summon Cornelius Vatch the Slag Baron (boss fight). Or cross the rail: Reflex DR 12 for a servo gauntlet and the site spent, failing for d8 damage.",
        tiers: (2, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Sound the furnace claxon",
                hint: "Summons Cornelius Vatch the Slag Baron. No retreat.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Log(
                        Tone::Danger,
                        "The claxon screams. Something enormous turns over.",
                    ),
                    Eff::Boss(2),
                ],
            },
            Opt {
                label: "Cross on the rail",
                hint: "Reflex DR 12: a servo gauntlet, or d8 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 12,
                    pass: &[
                        Eff::Log(
                            Tone::Good,
                            "You cross the rail and pick a gauntlet off the crane.",
                        ),
                        Eff::Give("servo_gauntlets"),
                        Eff::Resolve,
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The crane swings into you."),
                        Eff::Hurt(Who::Ctx, Dice::d(8)),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Wickless Smelter Hearth",
        sub: "Faction",
        desc: "Unlicensed threadwrights have hidden a warm hearth inside a dead smelter, and their looms click softly in the dark.",
        effect: "Sit by the hearth: party heals d4 and the Wickless note you (Fact 120). Or buy a glamour-mask chip for 30 scrip, site spent.",
        tiers: (2, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Sit by the threadwrights' hearth",
                hint: "Party heals d4. They keep your name in a loom.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Heal(Who::All, Dice::nd(1, 4)),
                    Eff::Log(Tone::Story, "The loom takes your name without asking."),
                    Eff::Fact(120),
                ],
            },
            Opt {
                label: "Buy a silent sigil",
                hint: "30 scrip. A glamour-mask chip. The hearth is spent.",
                req: &[Req::Scrip(30)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(30),
                    Eff::Give("chip_glamour_mask"),
                    Eff::Fact(120),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Welder's Locker",
        sub: "Puzzle",
        desc: "A welder's locker is sealed by a dial with no number on it, only the scorch marks where a hand has turned it.",
        effect: "Read the dial (Focus DR 11, retry on failure): a click advances to stage 1, failure costs d4 HP. At stage 1, force the lid (Brawn DR 13) for a fluxspike chip, or fail for d6 damage.",
        tiers: (2, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Read the dial",
                hint: "Focus DR 11. Success opens the first click.",
                req: &[Req::Stage(0)],
                once: Once::Never,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 11,
                    pass: &[Eff::Log(Tone::Good, "Click. Click. Click."), Eff::Stage(1)],
                    fail: &[
                        Eff::Log(Tone::Bad, "The dial spins back to zero."),
                        Eff::Hurt(Who::Ctx, Dice::d(4)),
                    ],
                }],
            },
            Opt {
                label: "Force the lid",
                hint: "Brawn DR 13 for a fluxspike chip. Fail for d6 damage.",
                req: &[Req::Stage(1)],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Brawn,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Loot, "The lid comes away in your hands."),
                        Eff::Give("chip_fluxspike"),
                        Eff::Resolve,
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The lid bites your knuckles."),
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Grafting Rack",
        sub: "Implant",
        desc: "A grafting rack, bolted to a slag-cooled floor, waits with its restraints open and a fresh tray of needles.",
        effect: "Pay 40 scrip for a muscle lattice implant (take d4 damage in the process). Or graft an unlicensed reflex weave for free, gaining Static. Site spent either way.",
        tiers: (2, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Graft a muscle lattice",
                hint: "40 scrip. Installs a muscle lattice; the rack bites for d4.",
                req: &[Req::Scrip(40)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(40),
                    Eff::Give("implant_muscle_lattice"),
                    Eff::Hurt(Who::Leader, Dice::d(4)),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Graft a reflex weave, unlicensed",
                hint: "Free. Installs a reflex weave and leaves you Static.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Give("implant_reflex_weave"),
                    Eff::Cond(Who::Leader, Condition::Static),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    // ===================================================================================
    // Sector 3 — Archive Annex: sealed Concord labs, data vaults, vat trials, turrets.
    // ===================================================================================
    Scenario {
        name: "Redacted Stair",
        sub: "Trap",
        desc: "A staircase runs through a sensor lattice, and the scanner lines lean toward you like a dog catching a scent.",
        effect: "On entry, each hero steps through: Focus DR 12 to read the lines, or gain Static and take d6 damage.",
        tiers: (3, 3),
        enter: &[
            Eff::Test {
                who: Who::All,
                ab: Ability::Focus,
                dr: 12,
                pass: &[Eff::Log(
                    Tone::Good,
                    "You read the scanner lines and step between them.",
                )],
                fail: &[
                    Eff::Log(Tone::Bad, "A sweep finds you."),
                    Eff::Cond(Who::Ctx, Condition::Static),
                    Eff::Hurt(Who::Ctx, Dice::d(6)),
                ],
            },
            Eff::Resolve,
        ],
        options: &[],
        afters: &[],
    },
    Scenario {
        name: "Cold Dormitory",
        sub: "Shrine",
        desc: "Rows of sleep pods hum in their cradles, and one of them still has a drone curled in its bed.",
        effect: "Lie in a pod (party purged and heals d8, site spent). Or wake the drone as an ally for 3 fights. Or rob a sedative: Reflex DR 12 for a stim, failing for Toxin.",
        tiers: (3, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Lie in a sleep pod",
                hint: "Party purged of afflictions and heals d8. The dormitory is spent.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Purge(Who::All),
                    Eff::Heal(Who::All, Dice::d(8)),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Wake the sleeping drone",
                hint: "A scout drone joins the party for 3 fights.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Ally(CompSpec {
                        name: "Scout Drone Nine",
                        hp: 6,
                        dmg: Dice::d(4),
                        armor: 0,
                        kind: CompanionKind::Drone,
                        fights: 3,
                    }),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Rob a sedative",
                hint: "Reflex DR 12: a random stim, or Toxin.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 12,
                    pass: &[
                        Eff::Log(Tone::Loot, "You palm a stim from the tray."),
                        Eff::GivePool(Pool::Stim),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The tray was a trap."),
                        Eff::Cond(Who::Ctx, Condition::Toxin),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Concord Sealed Vault",
        sub: "Faction",
        desc: "A Concord vault has a ledger chained to its door, and every line in it is signed by a clean suit who never existed.",
        effect: "Badge in as a clean suit (needs Focus +1; Focus DR 13: pass for an access chit and Fact 110, fail for Fact 111 and d6). Or pay 25 scrip to sign as a Delver for an override key, site spent. Or, with Fact 110, trade on your file for +1 Focus, site spent.",
        tiers: (3, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Badge in as a clean suit",
                hint: "Focus DR 13. Pass for an access chit; fail draws Concord wardens.",
                req: &[Req::Ability(Ability::Focus, 1)],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Story, "The clean lie holds for one door."),
                        Eff::Give("access_chit"),
                        Eff::Fact(110),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "A warden takes an interest in your badge."),
                        Eff::Fact(111),
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                    ],
                }],
            },
            Opt {
                label: "Sign the ledger as a Delver",
                hint: "25 scrip for an override key. The vault is spent.",
                req: &[Req::Scrip(25)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(25),
                    Eff::Give("override_key"),
                    Eff::Fact(110),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Trade on your Concord file",
                hint: "Needs the Concord file. Gain 1 Focus, spend the vault.",
                req: &[Req::Fact(110)],
                once: Once::Tile,
                eff: &[
                    Eff::Stat(Who::Leader, Ability::Focus, 1),
                    Eff::Log(Tone::Good, "A clean suit owes you a favour."),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Vat Trial",
        sub: "Gamble",
        desc: "A row of vats holds sealed tanks, and the placard above them reads VOLUNTEERS ONLY in a friendly font.",
        effect: "Volunteer the leader: roll d6. 1-2 the vat takes d6 and the leader becomes Leech-infested; 3-4 the party heals d4; 5-6 the leader gains +1 Brawn and +1 Luck. Site spent.",
        tiers: (3, 3),
        enter: &[],
        options: &[Opt {
            label: "Volunteer for the vat trial",
            hint: "A d6 gamble for the leader.",
            req: &[],
            once: Once::Tile,
            eff: &[
                Eff::Roll {
                    die: 6,
                    rows: &[
                        (
                            2,
                            &[
                                Eff::Log(Tone::Bad, "The vat fizzes and something latches on."),
                                Eff::Cond(Who::Leader, Condition::Leech),
                                Eff::Hurt(Who::Leader, Dice::d(6)),
                            ],
                        ),
                        (
                            4,
                            &[
                                Eff::Log(Tone::Good, "The fluid is warm and mostly harmless."),
                                Eff::Heal(Who::All, Dice::d(4)),
                            ],
                        ),
                        (
                            6,
                            &[
                                Eff::Log(Tone::Good, "The tank reads you as a perfect match."),
                                Eff::Stat(Who::Leader, Ability::Brawn, 1),
                                Eff::Luck(Who::Leader, 1),
                            ],
                        ),
                    ],
                },
                Eff::Resolve,
            ],
        }],
        afters: &[],
    },
    Scenario {
        name: "Glitch Corridor",
        sub: "Ambush",
        desc: "A corridor full of dead terminals flickers in and out of phase, and the hounds in it run through the walls.",
        effect: "Walk through: fight a sentry turret, a glitch hound and a dead-terminal shade (won: party gains a ward and scrip). Or slip under the flicker: Reflex DR 13 with a party of two or more to skip the fight, failing into the glitch hound.",
        tiers: (3, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Walk through the corridor",
                hint: "A sentry turret, a glitch hound and a dead-terminal shade.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Fight {
                    foes: &[
                        FoeSpec::Monster(16),
                        FoeSpec::Monster(23),
                        FoeSpec::Custom {
                            name: "Dead Terminal Shade",
                            hp: 9,
                            armor: 0,
                            attack: "Static lash",
                            dmg: Dice::d(6),
                            special: Special::Glitch,
                        },
                    ],
                    after: 0,
                }],
            },
            Opt {
                label: "Slip under the flicker together",
                hint: "Party of two or more. Reflex DR 13 to skip the fight.",
                req: &[Req::Party],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Good, "You slip through the gap in the phase."),
                        Eff::Resolve,
                    ],
                    fail: &[Eff::Fight {
                        foes: &[FoeSpec::Monster(23)],
                        after: 0,
                    }],
                }],
            },
        ],
        afters: &[&[Eff::Ward, Eff::Scrip(Dice::nd(2, 10)), Eff::Resolve]],
    },
    Scenario {
        name: "Archive Scrub",
        sub: "Puzzle",
        desc: "Three terminals still hold the archive index, and the scrub routine has been running so long it has started to dream.",
        effect: "Index terminal A, then B, then upload the scrub for a chip of overwrite (site spent). Or scrub blind: Focus DR 13 to jump straight to the upload stage, failing for Static.",
        tiers: (3, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Index terminal A",
                hint: "The first index.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Info, "Terminal A: 4,118 files, all of them misfiled."),
                    Eff::Stage(1),
                ],
            },
            Opt {
                label: "Index terminal B",
                hint: "The second index.",
                req: &[Req::Stage(1)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Info, "Terminal B: the index is a list of names."),
                    Eff::Stage(2),
                ],
            },
            Opt {
                label: "Upload the scrub",
                hint: "The final step. Gain a chip of overwrite.",
                req: &[Req::Stage(2)],
                once: Once::Tile,
                eff: &[Eff::Give("chip_overwrite"), Eff::Resolve],
            },
            Opt {
                label: "Scrub blind",
                hint: "Focus DR 13 to skip to the upload. Fail for Static.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Good, "The routine accepts a guess."),
                        Eff::Stage(2),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The scrub writes itself into you."),
                        Eff::Cond(Who::Ctx, Condition::Static),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Cortex Clinic",
        sub: "Implant",
        desc: "A clinic with glass cabinets of cortex lenses, most of them labelled for people who are no longer in the building.",
        effect: "Pay 30 scrip for a cortex lens (the clinic bites for d4). Or scrap a companion drone for an implant, site spent. Or pull a bad lens: Grit DR 12 for scrip, failing into Ringing.",
        tiers: (3, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Install a cortex lens",
                hint: "30 scrip. Installs a cortex lens; the clinic bites for d4.",
                req: &[Req::Scrip(30)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(30),
                    Eff::Give("implant_cortex_lens"),
                    Eff::Hurt(Who::Leader, Dice::d(4)),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Scrap the drone for parts",
                hint: "Needs a companion drone. Dismiss it for a random implant.",
                req: &[Req::Companion(CompanionKind::Drone)],
                once: Once::Tile,
                eff: &[
                    Eff::Dismiss(CompanionKind::Drone),
                    Eff::GivePool(Pool::Implant),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Pull a bad lens",
                hint: "Grit DR 12: scrip for a clean pull, Ringing if it snaps.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Grit,
                    dr: 12,
                    pass: &[
                        Eff::Log(Tone::Loot, "The lens comes out clean and sells well."),
                        Eff::Scrip(Dice::nd(1, 30)),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The lens snaps and rings in your skull."),
                        Eff::Cond(Who::Ctx, Condition::Ringing { tiles: 2 }),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Chip Vault",
        sub: "Vault",
        desc: "A sealed chip vault stands in the archive's heart, its racks of programs humming faintly like a sleeping choir.",
        effect: "Crack the vault (Focus DR 13 for a solar sear chip; fail for d6 damage). Or, with a Wickless sigil (Fact 120), borrow a dread static chip, site spent.",
        tiers: (3, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Crack the vault",
                hint: "Focus DR 13 for a solar sear chip. Fail for d6 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Loot, "A solar sear program slides into your palm."),
                        Eff::Give("chip_solar_sear"),
                        Eff::Resolve,
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The vault pings your cortex."),
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                    ],
                }],
            },
            Opt {
                label: "Borrow a Wickless sigil",
                hint: "Needs the Wickless hearth fact. Take a dread static chip.",
                req: &[Req::Fact(120)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Story, "The threadwrights left you a key."),
                    Eff::Give("chip_dread_static"),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    // ===================================================================================
    // Sector 4 — Lattice Cathedral: glass and light, runes, sentinels, choirs.
    // ===================================================================================
    Scenario {
        name: "Glass Nave",
        sub: "Trap",
        desc: "A nave of glass hangs in the dark, and each shard holds a little light that falls like rain when disturbed.",
        effect: "On entry, each hero crosses the nave: Reflex DR 13 or take d8 damage and gain Ringing.",
        tiers: (4, 4),
        enter: &[
            Eff::Test {
                who: Who::All,
                ab: Ability::Reflex,
                dr: 13,
                pass: &[Eff::Log(Tone::Good, "You dodge the shards.")],
                fail: &[
                    Eff::Log(Tone::Bad, "A shard cuts deep and sings in your skull."),
                    Eff::Hurt(Who::Ctx, Dice::nd(1, 8)),
                    Eff::Cond(Who::Ctx, Condition::Ringing { tiles: 2 }),
                ],
            },
            Eff::Resolve,
        ],
        options: &[],
        afters: &[],
    },
    Scenario {
        name: "Votive Font",
        sub: "Shrine",
        desc: "A font of votive glass is still full, and its surface shows the faces of the Lattice-wrights who filled it.",
        effect: "Each hero may drink once (the leader heals 2d4 and gains 1 Luck). Or pay 15 scrip to purge every affliction, site spent. Or drink deep for +2 max HP and Contaminated, site spent.",
        tiers: (4, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Drink from the font",
                hint: "Leader heals 2d4 and gains 1 Luck. Once per hero.",
                req: &[],
                once: Once::Hero,
                eff: &[
                    Eff::Heal(Who::Leader, Dice::nd(2, 4)),
                    Eff::Luck(Who::Leader, 1),
                ],
            },
            Opt {
                label: "Purge the font",
                hint: "15 scrip. Party is cleansed of every affliction. The font is spent.",
                req: &[Req::Scrip(15)],
                once: Once::Tile,
                eff: &[Eff::Pay(15), Eff::Purge(Who::All), Eff::Resolve],
            },
            Opt {
                label: "Drink deep",
                hint: "Leader gains 2 max HP and Contaminated. The font is spent.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::MaxHp(Who::Leader, 2),
                    Eff::Cond(Who::Leader, Condition::Contaminated),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Rune Cloister",
        sub: "Puzzle",
        desc: "Three runes are carved into a cloister wall, and they change colour whenever someone speaks near them.",
        effect: "Touch the first rune, then the second, then speak the third for a lantern ward chip (site spent). Or read the first aloud: Focus DR 14 skips to stage 2, failing for d8 damage.",
        tiers: (4, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Touch the first rune",
                hint: "The first rune warms under your palm.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Story, "The first rune turns from grey to gold."),
                    Eff::Stage(1),
                ],
            },
            Opt {
                label: "Touch the second rune",
                hint: "The second rune hums.",
                req: &[Req::Stage(1)],
                once: Once::Tile,
                eff: &[
                    Eff::Log(Tone::Story, "The second rune takes a breath."),
                    Eff::Stage(2),
                ],
            },
            Opt {
                label: "Speak the third rune",
                hint: "Gain a lantern ward chip. The cloister is spent.",
                req: &[Req::Stage(2)],
                once: Once::Tile,
                eff: &[Eff::Give("chip_lantern_ward"), Eff::Resolve],
            },
            Opt {
                label: "Read the first rune aloud",
                hint: "Focus DR 14 to skip to stage 2. Fail for d8 damage.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 14,
                    pass: &[
                        Eff::Log(Tone::Good, "The words are accepted in the wrong order."),
                        Eff::Stage(2),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The rune reads you back, aloud."),
                        Eff::Hurt(Who::Ctx, Dice::d(8)),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Choir Lantern",
        sub: "Boon",
        desc: "A lantern of white light hangs in the choir loft, and it sings whenever someone stands in its beam.",
        effect: "Stand in the light: party heals d6 and gains a ward for the next monsters, site spent. Or chant along: the best Focus hero tests DR 13 for 2 XP, failing for d4 damage.",
        tiers: (4, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Stand in the light",
                hint: "Party heals d6 and a wall of light stands ready. The lantern is spent.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Heal(Who::All, Dice::d(6)), Eff::Ward, Eff::Resolve],
            },
            Opt {
                label: "Chant along",
                hint: "Best Focus hero: DR 13 for 2 XP, or d4 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Best(Ability::Focus),
                    ab: Ability::Focus,
                    dr: 13,
                    pass: &[
                        Eff::Xp(2),
                        Eff::Log(Tone::Good, "The lantern answers your note."),
                    ],
                    fail: &[Eff::Hurt(Who::Ctx, Dice::d(4))],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Threadmarket Stall",
        sub: "Faction",
        desc: "A Wickless stall has been set up between two pillars, selling threads that remember the shape of their last owner.",
        effect: "Trade a chip for a chip (the offered chip is taken, a random one given, Fact 121, stall spent). Or buy a pocket void chip for 35 scrip (stall spent). Or hear a rumour (Fact 122, 2 XP).",
        tiers: (4, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Trade a chip for a chip",
                hint: "Give up one chip for a random one.",
                req: &[Req::Item(Match::Chip)],
                once: Once::Tile,
                eff: &[
                    Eff::Take(Match::Chip),
                    Eff::GivePool(Pool::Chip),
                    Eff::Fact(121),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Buy a pocket void",
                hint: "35 scrip. A pocket void chip. The stall is spent.",
                req: &[Req::Scrip(35)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(35),
                    Eff::Give("chip_pocket_void"),
                    Eff::Fact(121),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Hear a rumour",
                hint: "Gain 2 XP and learn of the Wickless routes.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Fact(122),
                    Eff::Xp(2),
                    Eff::Log(Tone::Story, "Keep to the threads below the second choir."),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Gilded Reliquary",
        sub: "Cache",
        desc: "A gilded reliquary sits on a plinth that has been swept clean, and a lattice-wright's name is written on the lid.",
        effect: "Pry it open (Brawn DR 13): a salvage relic and the reliquary is spent, or d6 damage on a slip. Or, with Grit 2 or better, empty the offering tray for a random armour piece (spent at once).",
        tiers: (4, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Pry it open",
                hint: "Brawn DR 13 for a salvage relic. Fail for d6 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Brawn,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Loot, "The lid lifts on a relic."),
                        Eff::Give("salvage_relic"),
                        Eff::Resolve,
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The lid drops on your hand."),
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                    ],
                }],
            },
            Opt {
                label: "Empty the offering tray",
                hint: "Grit 2 or better. A random armour piece. The reliquary is spent.",
                req: &[Req::Ability(Ability::Grit, 2)],
                once: Once::Tile,
                eff: &[Eff::GivePool(Pool::Armor), Eff::Resolve],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Sentinel Nave",
        sub: "Fight",
        desc: "A rune sentinel stands guard in the nave, and a choir of drones hangs above it, tuning the air.",
        effect: "Enter the nave: fight a rune sentinel and a choir of drones (won: 4 XP and 2d12 scrip).",
        tiers: (4, 4),
        enter: &[],
        options: &[Opt {
            label: "Enter the sentinel nave",
            hint: "A rune sentinel and a choir of drones.",
            req: &[],
            once: Once::Tile,
            eff: &[Eff::Fight {
                foes: &[FoeSpec::Monster(26), FoeSpec::Group(27)],
                after: 0,
            }],
        }],
        afters: &[&[Eff::Xp(4), Eff::Scrip(Dice::nd(2, 12)), Eff::Resolve]],
    },
    Scenario {
        name: "Cloak Chamber",
        sub: "Stealth",
        desc: "The chapter's wardens patrol a chamber lit by candles, and their voices do not carry past the first column.",
        effect: "Slip past under a shroud: Reflex DR 13 for two chambers of stealth, failing into a Hollow Pilgrim who wants to talk.",
        tiers: (4, 4),
        enter: &[],
        options: &[Opt {
            label: "Slip past under a shroud",
            hint: "Reflex DR 13: foes ignore you for two chambers. Fail into a pilgrim.",
            req: &[],
            once: Once::Tile,
            eff: &[Eff::Test {
                who: Who::Leader,
                ab: Ability::Reflex,
                dr: 13,
                pass: &[
                    Eff::Cloak(2),
                    Eff::Log(Tone::Good, "The candles bend away from you."),
                    Eff::Resolve,
                ],
                fail: &[Eff::Fight {
                    foes: &[FoeSpec::Monster(30)],
                    after: 0,
                }],
            }],
        }],
        afters: &[&[
            Eff::Log(
                Tone::Story,
                "The pilgrim sighs and forgives you the wrong shoes.",
            ),
            Eff::Resolve,
        ]],
    },
    // ===================================================================================
    // Sector 5 — The Heartwell: pulsing magenta, Hushborn, the Tap's own hum.
    // ===================================================================================
    Scenario {
        name: "Tap Vein Scorch",
        sub: "Trap",
        desc: "A vein of living light runs through the rock, and the Tap's hum rises in pitch every time someone passes.",
        effect: "On entry, each hero passes: Grit DR 13 or take d10 damage and gain HushVenom (a combat-only venom).",
        tiers: (5, 5),
        enter: &[
            Eff::Test {
                who: Who::All,
                ab: Ability::Grit,
                dr: 13,
                pass: &[Eff::Log(Tone::Good, "The hum washes over you and recedes.")],
                fail: &[
                    Eff::Log(Tone::Bad, "The vein opens and spits light."),
                    Eff::Hurt(Who::Ctx, Dice::d(10)),
                    Eff::Cond(Who::Ctx, Condition::HushVenom),
                ],
            },
            Eff::Resolve,
        ],
        options: &[],
        afters: &[],
    },
    Scenario {
        name: "Mirror Pool",
        sub: "Hazard",
        desc: "A pool of black water reflects the room a half-second late, and the reflection is leaning closer.",
        effect: "Look into the pool: gain 1 Focus and an echo that joins the next fight, and 2 XP (not spent). Or smash it: the leader takes d8 damage and gains 2 Luck, site spent.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Look into the pool",
                hint: "+1 Focus, 2 XP, and an echo will join the next fight.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Stat(Who::Leader, Ability::Focus, 1),
                    Eff::Xp(2),
                    Eff::Echo,
                    Eff::Log(Tone::Story, "Your reflection answers a half-second late."),
                ],
            },
            Opt {
                label: "Smash the pool",
                hint: "Leader takes d8 and gains 2 Luck. The pool is spent.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Hurt(Who::Leader, Dice::d(8)),
                    Eff::Luck(Who::Leader, 2),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Static Confessional",
        sub: "Shrine",
        desc: "A confessional booth hums with static, and the grille inside still has a voice behind it, forgiving and tired.",
        effect: "Surrender a memory (each hero once): lose 1 Focus and heal fully. Or pay 40 scrip to purge every affliction and heal the party fully, site spent.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Surrender a memory",
                hint: "Leader loses 1 Focus and is restored to full health. Once per hero.",
                req: &[],
                once: Once::Hero,
                eff: &[
                    Eff::Stat(Who::Leader, Ability::Focus, -1),
                    Eff::HealFull(Who::Leader),
                ],
            },
            Opt {
                label: "Pay for a clean slate",
                hint: "40 scrip. Party purged and fully healed. The booth is spent.",
                req: &[Req::Scrip(40)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(40),
                    Eff::Purge(Who::All),
                    Eff::HealFull(Who::All),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Hushborn Choir",
        sub: "Ambush",
        desc: "The Hushborn stand in a choir pew, their mouths open in the same unending note, and they turn as one when you enter.",
        effect: "Descend into the choir: fight a Hushborn thrall and a static maw (won: a salvage core and scrip). Or pray for quiet: Focus DR 14 for a cloak of two chambers, failing into an echo double.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Descend into the choir",
                hint: "A Hushborn thrall and a static maw.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Fight {
                    foes: &[FoeSpec::Monster(32), FoeSpec::Monster(35)],
                    after: 0,
                }],
            },
            Opt {
                label: "Pray for quiet",
                hint: "Focus DR 14 for two chambers of cloak. Fail into an echo double.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 14,
                    pass: &[
                        Eff::Cloak(2),
                        Eff::Log(Tone::Good, "The choir forgets you for a while."),
                        Eff::Resolve,
                    ],
                    fail: &[Eff::Fight {
                        foes: &[FoeSpec::Monster(33)],
                        after: 0,
                    }],
                }],
            },
        ],
        afters: &[&[
            Eff::Give("salvage_core"),
            Eff::Scrip(Dice::nd(2, 15)),
            Eff::Resolve,
        ]],
    },
    Scenario {
        name: "Marrow Engine",
        sub: "Gamble",
        desc: "A marrow engine turns in the rock, grinding bone into light, and its gauge reads ready for a sacrifice.",
        effect: "Feed it 20 scrip and roll d6: 1-2 it bites for d10; 3-4 you gain 2d10 scrip; 5-6 an implant (the engine is spent). Or crank it by hand: Brawn DR 14 for +1 Brawn (spent), failing into Leech and d6 damage.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Feed it 20 scrip",
                hint: "20 scrip. A d6 gamble: damage, scrip back, or an implant.",
                req: &[Req::Scrip(20)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(20),
                    Eff::Roll {
                        die: 6,
                        rows: &[
                            (
                                2,
                                &[
                                    Eff::Log(Tone::Bad, "The engine bites."),
                                    Eff::Hurt(Who::Leader, Dice::d(10)),
                                ],
                            ),
                            (
                                4,
                                &[
                                    Eff::Log(Tone::Loot, "Bone-coins fall out of the gears."),
                                    Eff::Scrip(Dice::nd(2, 10)),
                                ],
                            ),
                            (
                                6,
                                &[
                                    Eff::Log(Tone::Loot, "The gears spit out a fresh implant."),
                                    Eff::GivePool(Pool::Implant),
                                ],
                            ),
                        ],
                    },
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Crank it by hand",
                hint: "Brawn DR 14 for +1 Brawn. Fail for Leech and d6 damage.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Brawn,
                    dr: 14,
                    pass: &[Eff::Stat(Who::Ctx, Ability::Brawn, 1), Eff::Resolve],
                    fail: &[
                        Eff::Cond(Who::Ctx, Condition::Leech),
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Severed Chapel",
        sub: "Faction",
        desc: "A chapel of the Hush sits where the Tap was first driven in, and it asks each visitor for a token of what they have lost.",
        effect: "Hand over a Hushborn trophy for a thread codex (Fact 130, site spent). Or listen to the Hush: Focus DR 14 for 3 XP and Fact 130, failing into HushVenom and losing a random item.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Hand over a Hushborn trophy",
                hint: "Needs a Hushborn trophy. Gain a threadcodex and the Hush fact.",
                req: &[Req::Trophy(Tag::Hushborn)],
                once: Once::Tile,
                eff: &[
                    Eff::TakeTrophy(Tag::Hushborn),
                    Eff::Give("threat_codex"),
                    Eff::Fact(130),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Listen to the Hush",
                hint: "Focus DR 14: 3 XP and the Hush fact, or HushVenom and a lost item.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 14,
                    pass: &[
                        Eff::Xp(3),
                        Eff::Fact(130),
                        Eff::Log(Tone::Story, "It sounds like a voice you once trusted."),
                    ],
                    fail: &[
                        Eff::Cond(Who::Ctx, Condition::HushVenom),
                        Eff::LoseRandom(Who::Ctx),
                        Eff::Log(Tone::Bad, "Something inside you takes the offering."),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Implant Forge",
        sub: "Implant",
        desc: "A forge of cooled lumen glass still works, and its arms hold implants that have not yet decided whose they are.",
        effect: "Pay 60 scrip for a targeting eye (Static afterwards). Or fit a hemal pump without anaesthetic: 2d6 damage. Or, if you carry an implant, recalibrate it: purge and +1 Reflex, once per hero.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Fit a targeting eye",
                hint: "60 scrip. Installs a targeting eye. The forge is spent.",
                req: &[Req::Scrip(60)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(60),
                    Eff::Give("implant_targeting_eye"),
                    Eff::Cond(Who::Leader, Condition::Static),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Fit a hemal pump, no anaesthetic",
                hint: "Installs a hemal pump; 2d6 damage to the leader. The forge is spent.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Give("implant_hemal_pump"),
                    Eff::Hurt(Who::Leader, Dice::nd(2, 6)),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Recalibrate your implants",
                hint: "Carry an implant. Purge the leader and gain +1 Reflex, once per hero.",
                req: &[Req::Cyber],
                once: Once::Hero,
                eff: &[
                    Eff::Purge(Who::Leader),
                    Eff::Stat(Who::Leader, Ability::Reflex, 1),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Pale Ledger Debt Vault",
        sub: "Faction",
        desc: "A vault of pale ledger-stone holds debts that are older than the Concord, and the interest on every one is still compounding.",
        effect: "Take a debt: 2d20 scrip and Fact 135, site open. Or settle a tab for 30 scrip: +1 Luck and Fact 136, site spent. Or sign away 1 Focus (needs Focus 0 or better) for 3d20 scrip, site spent.",
        tiers: (5, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Take a debt",
                hint: "2d20 scrip now. The ledger remembers the interest.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Scrip(Dice::nd(2, 20)),
                    Eff::Fact(135),
                    Eff::Log(Tone::Story, "The ledger writes your name in red."),
                ],
            },
            Opt {
                label: "Settle a tab",
                hint: "30 scrip. +1 Luck and the Ledger's favour. The vault is spent.",
                req: &[Req::Scrip(30)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(30),
                    Eff::Luck(Who::Leader, 1),
                    Eff::Fact(136),
                    Eff::Resolve,
                ],
            },
            Opt {
                label: "Sign away Focus",
                hint: "Leader loses 1 Focus for 3d20 scrip. The vault is spent.",
                req: &[Req::Ability(Ability::Focus, 0)],
                once: Once::Tile,
                eff: &[
                    Eff::Stat(Who::Leader, Ability::Focus, -1),
                    Eff::Scrip(Dice::nd(3, 20)),
                    Eff::Fact(135),
                    Eff::Resolve,
                ],
            },
        ],
        afters: &[],
    },
];
