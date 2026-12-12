//! Contacts: people met in the Grid (traders, fixers, patients, rivals). Pure data; see `scenario.rs`.
//!
//! 36 contacts in four tier blocks of nine: 0–8 sectors 1–2, 9–17 sectors 2–3, 18–26 sectors 3–4,
//! 27–35 sectors 4–5. Mix: 8 traders, 8 quest-givers, 5 allies, 5 gamblers/fixers, 5 service
//! providers, 5 hostile or treacherous. Facts used: 140..=151, 155, 157, 158.

use crate::bestiary::Tag;
use crate::game::Tone;
use crate::hero::{CompanionKind, Condition};
use crate::rng::Dice;
use crate::scenario::*;
use crate::stats::Ability;

pub static CONTACTS: &[Scenario] = &[
    // ---- Tiers 1–2 -------------------------------------------------------------------------
    Scenario {
        name: "Pell Gorrow",
        sub: "Rustchoir scrap-peddler",
        desc: "A hunched man in a cassock stitched from radiator grilles, selling dented miracles from a cart that hums when nobody touches it.",
        effect: "Trader: patch and mend stims, shiv, padded coat, shield cell, 2 random extras. Buys salvage at half value.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Browse the cart",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &[
                        "patch_stim",
                        "mend_stim",
                        "shiv",
                        "padded_coat",
                        "shield_cell_3",
                    ],
                    random: 2,
                    buys: true,
                    rate: 50,
                }],
            },
            Opt {
                label: "Ask for the parish gossip",
                hint: "Hear what the pews are saying.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Log(
                        Tone::Story,
                        "The bells in the lower sump are ringing in the wrong key.",
                    ),
                    Eff::Luck(Who::Leader, 1),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Quartermaster Ysolde Marrowby",
        sub: "Meridian Concord quartermaster",
        desc: "Her clean grey suit has not a single drip on it, though everything in the Grid is dripping. She sells what the Concord insists it never issued.",
        effect: "Trader: surge stim, plate vest, access chit, override key, 1 random extra. Does not buy.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Requisition from her",
                hint: "Sign for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &["surge_stim", "plate_vest", "access_chit", "override_key"],
                    random: 1,
                    buys: false,
                    rate: 0,
                }],
            },
            Opt {
                label: "Sign a clearance slip for a bypass rig",
                hint: "Costs 60 scrip.",
                req: &[Req::Scrip(60)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(60),
                    Eff::Give("bypass_rig"),
                    Eff::Log(Tone::Info, "Her stamp is still wet."),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Oriel Eel",
        sub: "Pale Ledger smuggler",
        desc: "He wears a diving-bell helmet with the glass painted over, and he never offers anything before he has named the price.",
        effect: "Trader: fluxspike and arc-lash chips, bypass rig, reflex stim, 1 random extra; buys at 40%. Also a loan (2d10 scrip) repaid with one salvage.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Name a price",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &[
                        "chip_fluxspike",
                        "chip_arc_lash",
                        "bypass_rig",
                        "reflex_stim",
                    ],
                    random: 1,
                    buys: true,
                    rate: 40,
                }],
            },
            Opt {
                label: "Take a Ledger advance",
                hint: "Interest starts at the next chamber.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Scrip(Dice::nd(2, 10)),
                    Eff::Stage(1),
                    Eff::Log(
                        Tone::Danger,
                        "The advance is on the books. So is the interest.",
                    ),
                ],
            },
            Opt {
                label: "Repay the advance in salvage",
                hint: "Needs a piece of salvage.",
                req: &[Req::Stage(1), Req::Item(Match::Salvage)],
                once: Once::Never,
                eff: &[
                    Eff::Take(Match::Salvage),
                    Eff::Stage(2),
                    Eff::Fact(146),
                    Eff::Log(Tone::Good, "He stamps the slip and calls you a client."),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Abbess Ferrin Dunne",
        sub: "Rustchoir abbess",
        desc: "She rolls her own chair down the aisle of a flooded chapel, singing to the pump motors so they keep their rhythm.",
        effect: "Quest: bring a Machine trophy for 2d8 scrip and Fact 140. Otherwise a blessing heals the party once.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Offer a Machine trophy",
                hint: "She fixes it to the pump.",
                req: &[Req::Trophy(Tag::Machine)],
                once: Once::Tile,
                eff: &[
                    Eff::TakeTrophy(Tag::Machine),
                    Eff::Scrip(Dice::nd(2, 8)),
                    Eff::Fact(140),
                    Eff::Log(
                        Tone::Good,
                        "The pump sings a new note, and she calls you a friend of the choir.",
                    ),
                ],
            },
            Opt {
                label: "Ask for a blessing",
                hint: "Heal the party.",
                req: &[],
                once: Once::Hero,
                eff: &[
                    Eff::Heal(Who::All, Dice::d(4)),
                    Eff::Log(Tone::Good, "Her hands are warm and smell of machine oil."),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Cadet Sorrel Vane",
        sub: "Meridian Concord cadet",
        desc: "A cadet with a freshly ironed collar and a voice that has not learned to lie yet; he keeps glancing up at the ventilation grilles.",
        effect: "Quest chain: accept the errand, bring an access chit for an override key, report back for 2d20 scrip and Fact 141.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Accept his errand",
                hint: "Find him a way through the gate.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Stage(1),
                    Eff::Log(
                        Tone::Story,
                        "Get him the chit. He will remember who helped.",
                    ),
                ],
            },
            Opt {
                label: "Hand over an access chit",
                hint: "Trade the chit for an override key.",
                req: &[Req::Stage(1), Req::Item(Match::Named("Access chit"))],
                once: Once::Never,
                eff: &[
                    Eff::Take(Match::Named("Access chit")),
                    Eff::Give("override_key"),
                    Eff::Stage(2),
                ],
            },
            Opt {
                label: "Report back",
                hint: "Collect his thanks.",
                req: &[Req::Stage(2)],
                once: Once::Never,
                eff: &[Eff::Scrip(Dice::nd(2, 20)), Eff::Fact(141), Eff::Gone],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Ruth Brassbone",
        sub: "Rustchoir mercenary",
        desc: "A brass-knuckled fighter with a sawn-off chapel bell on her back. She says the bell rings when she is about to die, and it has not rung yet.",
        effect: "Ally: fighter, 8 HP, d6 damage, stays for 3 fights. Hiring costs 40 scrip.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Hire her for 40 scrip",
                hint: "Costs 40 scrip.",
                req: &[Req::Scrip(40)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(40),
                    Eff::Ally(CompSpec {
                        name: "Ruth Brassbone",
                        hp: 8,
                        dmg: Dice::d(6),
                        armor: 0,
                        kind: CompanionKind::Fighter,
                        fights: 3,
                    }),
                ],
            },
            Opt {
                label: "Ask about the bell",
                hint: "Hear her story.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Log(
                        Tone::Story,
                        "The bell was her sister's. Her sister is still down here, somewhere.",
                    ),
                    Eff::Luck(Who::Leader, 1),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Odo Crake",
        sub: "Pale Ledger dice-runner",
        desc: "A gaunt man shuffles a deck of bone chips with the wrong number of suits, and he will wager anything you can carry.",
        effect: "Gamble: stake 20 scrip on a d6. 1–2 lose it, 3–4 get it back, 5–6 win 2d20. Or a Focus test to read your palm.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Stake 20 scrip",
                hint: "Costs 20 scrip.",
                req: &[Req::Scrip(20)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(20),
                    Eff::Roll {
                        die: 6,
                        rows: &[
                            (
                                2,
                                &[Eff::Log(
                                    Tone::Bad,
                                    "Crake sweeps the chips into his sleeve. Your stake is gone.",
                                )],
                            ),
                            (
                                4,
                                &[
                                    Eff::Log(
                                        Tone::Info,
                                        "A push. He hands the stake back without a smile.",
                                    ),
                                    Eff::Scrip(Dice::d(20)),
                                ],
                            ),
                            (
                                6,
                                &[
                                    Eff::Log(Tone::Good, "The bone chips land in your favour."),
                                    Eff::Scrip(Dice::nd(2, 20)),
                                ],
                            ),
                        ],
                    },
                ],
            },
            Opt {
                label: "Let him read your palm",
                hint: "Focus test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 12,
                    pass: &[
                        Eff::Log(
                            Tone::Good,
                            "He sees your next fight in the lines of your palm.",
                        ),
                        Eff::Luck(Who::Ctx, 1),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "He reads your pockets instead."),
                        Eff::LoseRandom(Who::Ctx),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Sister Mire Hollin",
        sub: "Rustchoir nurse",
        desc: "She drapes wet cloth over the sick and whispers to the pumps; her clinic is a drained pool with a single lamp.",
        effect: "Healing for scrip: 15 scrip for d8 HP to the party; 40 scrip for full restoration and a purge of afflictions.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Heal the party (15 scrip)",
                hint: "Costs 15 scrip.",
                req: &[Req::Scrip(15)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(15),
                    Eff::Heal(Who::All, Dice::d(8)),
                    Eff::Log(
                        Tone::Good,
                        "The wet cloths steam. Everyone breathes easier.",
                    ),
                ],
            },
            Opt {
                label: "Full restoration (40 scrip)",
                hint: "Costs 40 scrip.",
                req: &[Req::Scrip(40)],
                once: Once::Never,
                eff: &[Eff::Pay(40), Eff::HealFull(Who::All), Eff::Purge(Who::All)],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Knuckle Vasso",
        sub: "Pale Ledger enforcer",
        desc: "He offers a shared bottle of grain spirit in a wide corridor; the three men behind him are already cracking their knuckles.",
        effect: "Ambush: drink with him (lose d4 HP, fight a Scrapper Kid; victory pays 2d20 scrip and he leaves). Or pay a 20 scrip toll to pass.",
        tiers: (1, 2),
        enter: &[],
        options: &[
            Opt {
                label: "Accept the drink",
                hint: "Fight the men behind him.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Hurt(Who::Leader, Dice::d(4)),
                    Eff::Fight {
                        foes: &[FoeSpec::Group(3)],
                        after: 0,
                    },
                ],
            },
            Opt {
                label: "Pay the toll",
                hint: "Costs 20 scrip.",
                req: &[Req::Scrip(20)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(20),
                    Eff::Gone,
                    Eff::Log(Tone::Info, "He pockets the toll and looks away."),
                ],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(2, 20)),
            Eff::Gone,
            Eff::Log(
                Tone::Loot,
                "Vasso's men leave his pockets full of your salvage.",
            ),
        ]],
    },
    // ---- Tiers 2–3 -------------------------------------------------------------------------
    Scenario {
        name: "Ketterly Thorn-Glass",
        sub: "Wickless herbwife",
        desc: "Her stall hangs from a dead bridge cable, strung with dried lumen-moss and tiny glass vials that ring like wind chimes.",
        effect: "Trader: lantern-ward chip, rally stim, glamour mask chip, 2 random extras; buys at 60%. Or light a ward against the next monsters.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Browse the vials",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &["chip_lantern_ward", "rally_stim", "chip_glamour_mask"],
                    random: 2,
                    buys: true,
                    rate: 60,
                }],
            },
            Opt {
                label: "Light a ward",
                hint: "Ward against the next monsters.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Ward],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Mother Alder Strand",
        sub: "Wickless brewer",
        desc: "An old threadwright who brews stims from lumen-moss in a copper kettle, her hands never still as she folds paper birds.",
        effect: "Trader: focus, grit and brawn stims; buys at 60%. Or a free brew restores d4 HP.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Buy a brew",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &["focus_stim", "grit_stim", "brawn_stim"],
                    random: 0,
                    buys: true,
                    rate: 60,
                }],
            },
            Opt {
                label: "Drink the free tea",
                hint: "Restore a little HP.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Heal(Who::Leader, Dice::d(4)),
                    Eff::Log(Tone::Good, "It tastes of pennies and rain."),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Halvard Wire",
        sub: "Pale Ledger armourer",
        desc: "A pale, fastidious armourer in a shuttered tram cabin, wearing gloves to handle the plates he sells.",
        effect: "Trader: riot harness, ceramic shell, shield cell (5), 1 random extra; buys armour at 50%. Or trade armour and 50 scrip for a ceramic shell.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Look at the racks",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &["riot_harness", "ceramic_shell", "shield_cell_5"],
                    random: 1,
                    buys: true,
                    rate: 50,
                }],
            },
            Opt {
                label: "Refit: armour and 50 scrip for a ceramic shell",
                hint: "Needs armour and 50 scrip.",
                req: &[Req::Scrip(50), Req::Item(Match::Armor)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(50),
                    Eff::Take(Match::Armor),
                    Eff::Give("ceramic_shell"),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Tallow the Listener",
        sub: "Hush defector",
        desc: "A former Concord listener whose ears were replaced by a humming tuning fork; he asks questions in a voice that is not quite his own.",
        effect: "Quest: bring a Hushborn trophy for a pain governor, a purge and Fact 143. Or take a Static curse for +2 Luck.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Offer a Hushborn trophy",
                hint: "He hums in approval.",
                req: &[Req::Trophy(Tag::Hushborn)],
                once: Once::Tile,
                eff: &[
                    Eff::TakeTrophy(Tag::Hushborn),
                    Eff::Purge(Who::All),
                    Eff::Give("implant_pain_governor"),
                    Eff::Fact(143),
                ],
            },
            Opt {
                label: "Ask what the Hush wants",
                hint: "Take a Static curse for +2 Luck.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Cond(Who::Leader, Condition::Static),
                    Eff::Luck(Who::Leader, 2),
                    Eff::Log(
                        Tone::Danger,
                        "It wants you to listen. You do, against your will.",
                    ),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Lamp-keeper Ondine Greywick",
        sub: "Wickless lamp-keeper",
        desc: "A woman whose lamp burns in the colour of her last memory; she needs a spirit's residue to re-kindle the old wicks.",
        effect: "Quest: hand over a Spirit trophy for a dislocation chip and Fact 142. Or a night in her shelter heals the leader once.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Offer a Spirit trophy",
                hint: "Needs a Spirit trophy.",
                req: &[Req::Trophy(Tag::Spirit)],
                once: Once::Tile,
                eff: &[
                    Eff::TakeTrophy(Tag::Spirit),
                    Eff::Give("chip_dislocate"),
                    Eff::Fact(142),
                    Eff::Log(
                        Tone::Good,
                        "The wick catches, and a stranger's laughter fills the room.",
                    ),
                ],
            },
            Opt {
                label: "Rest in her shelter",
                hint: "Heal the leader.",
                req: &[],
                once: Once::Hero,
                eff: &[
                    Eff::Heal(Who::Leader, Dice::d(6)),
                    Eff::Log(
                        Tone::Good,
                        "She hangs a wet blanket over the lamp and lets you sleep.",
                    ),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Vesper, Mote of Glass",
        sub: "Wickless beacon-spirit",
        desc: "A moth-sized light with a human face on one wing, drifting at shoulder height and speaking in the tones of an old friend.",
        effect: "Ally: beacon (+2 to hit for the party, does not fight), stays for the whole run. Costs 30 scrip.",
        tiers: (2, 3),
        enter: &[],
        options: &[Opt {
            label: "Take the mote as a companion",
            hint: "Costs 30 scrip.",
            req: &[Req::Scrip(30)],
            once: Once::Tile,
            eff: &[
                Eff::Pay(30),
                Eff::Ally(CompSpec {
                    name: "Vesper, Mote of Glass",
                    hp: 4,
                    dmg: Dice::d(2),
                    armor: 0,
                    kind: CompanionKind::Beacon,
                    fights: 0,
                }),
            ],
        }],
        afters: &[],
    },
    Scenario {
        name: "Oriel Tanner",
        sub: "Meridian Concord clerk",
        desc: "A bureau clerk with ink to the elbows, who offers a licensed bargain and rolls your focus against his rubber stamp.",
        effect: "Gamble: stake 25 scrip on a Focus test (DR 12). Pass wins 3d20 scrip; fail inflicts Ringing. Or let him audit your pockets (Reflex test).",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Stake 25 scrip on your focus",
                hint: "Costs 25 scrip.",
                req: &[Req::Scrip(25)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(25),
                    Eff::Test {
                        who: Who::Leader,
                        ab: Ability::Focus,
                        dr: 12,
                        pass: &[
                            Eff::Log(
                                Tone::Good,
                                "APPROVED, he stamps, and pushes a purse across the desk.",
                            ),
                            Eff::Scrip(Dice::nd(3, 20)),
                        ],
                        fail: &[
                            Eff::Log(Tone::Bad, "DENIED. A ringing starts behind your eyes."),
                            Eff::Cond(Who::Ctx, Condition::Ringing { tiles: 2 }),
                        ],
                    },
                ],
            },
            Opt {
                label: "Let him audit your pockets",
                hint: "Reflex test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 12,
                    pass: &[
                        Eff::Scrip(Dice::d(20)),
                        Eff::Log(
                            Tone::Good,
                            "You catch his hand before he finishes the count.",
                        ),
                    ],
                    fail: &[
                        Eff::LoseRandom(Who::Ctx),
                        Eff::Log(
                            Tone::Bad,
                            "Your pockets are lighter than when you walked in.",
                        ),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Clinic-keeper Sennet Vauk",
        sub: "Meridian Concord surgeon",
        desc: "A cheerful surgeon in a sterile smock who keeps his implants in glass jars labelled with the names of their previous owners.",
        effect: "Implant installation: reflex weave for 90 scrip, muscle lattice for 120 scrip. Or sell him a spare implant for 2d30 scrip.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Install a reflex weave (90 scrip)",
                hint: "Costs 90 scrip.",
                req: &[Req::Scrip(90)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(90),
                    Eff::Give("implant_reflex_weave"),
                    Eff::Log(
                        Tone::Good,
                        "The incision closes so cleanly it does not count as a wound.",
                    ),
                ],
            },
            Opt {
                label: "Install a muscle lattice (120 scrip)",
                hint: "Costs 120 scrip.",
                req: &[Req::Scrip(120)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(120),
                    Eff::Give("implant_muscle_lattice"),
                    Eff::Log(Tone::Good, "He taps the new lattice with a pen. It sings."),
                ],
            },
            Opt {
                label: "Sell him a spare implant",
                hint: "Needs an implant.",
                req: &[Req::Item(Match::Implant)],
                once: Once::Never,
                eff: &[Eff::Take(Match::Implant), Eff::Scrip(Dice::nd(2, 30))],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Threadwitch Maud Harrowgate",
        sub: "Wickless fate-spinner",
        desc: "She spins a silver line across your path and offers to read your thread; her smile stops working the moment she sees you reach for a sigil.",
        effect: "Treachery: a Focus test (DR 12) to let her read you. Failing cuts the thread and she fights (10 HP, d6). Or pay 50 scrip for a chip.",
        tiers: (2, 3),
        enter: &[],
        options: &[
            Opt {
                label: "Let her read your thread",
                hint: "Focus test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 12,
                    pass: &[
                        Eff::Luck(Who::Ctx, 2),
                        Eff::Log(
                            Tone::Good,
                            "The thread is long and bright. She says so, twice.",
                        ),
                    ],
                    fail: &[
                        Eff::Log(Tone::Danger, "The thread snaps, and she cuts you off."),
                        Eff::Fight {
                            foes: &[FoeSpec::SelfContact {
                                hp: 10,
                                armor: 0,
                                attack: "Silver thread",
                                dmg: Dice::d(6),
                            }],
                            after: 0,
                        },
                    ],
                }],
            },
            Opt {
                label: "Buy a sigil chip (50 scrip)",
                hint: "Costs 50 scrip.",
                req: &[Req::Scrip(50)],
                once: Once::Never,
                eff: &[Eff::Pay(50), Eff::Give("chip_overwrite")],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(2, 20)),
            Eff::Log(
                Tone::Loot,
                "Her spool of silver is worth something to the right buyer.",
            ),
        ]],
    },
    // ---- Tiers 3–4 -------------------------------------------------------------------------
    Scenario {
        name: "Apothecary Loom Vantrell",
        sub: "Meridian Concord pharmacist",
        desc: "Behind a brass counter of licensed lumen jars, a pharmacist in a laminated mask measures doses to the milligram.",
        effect: "Trader: revive stim, null lance chip, solar sear chip, 1 random extra; buys at 35%. Or buy a ward permit for 40 scrip.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Show your licence and browse",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &["revive_stim", "chip_null_lance", "chip_solar_sear"],
                    random: 1,
                    buys: true,
                    rate: 35,
                }],
            },
            Opt {
                label: "Buy a ward permit (40 scrip)",
                hint: "Costs 40 scrip.",
                req: &[Req::Scrip(40)],
                once: Once::Never,
                eff: &[Eff::Pay(40), Eff::Ward],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Corr Heddle the Tallyman",
        sub: "Pale Ledger tally-officer",
        desc: "A debt-tally officer in a rolling cart of ledgers, recording everything you say in a book that is always open to your name.",
        effect: "Trader: needle SMG, ghostcloak, threat codex, 1 random extra; buys at 45%. Or clear your tab for 30 scrip to slip away for 3 chambers.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Open the ledger",
                hint: "Trade for stock.",
                req: &[],
                once: Once::Never,
                eff: &[Eff::Shop {
                    stock: &["needle_smg", "ghostcloak", "threat_codex"],
                    random: 1,
                    buys: true,
                    rate: 45,
                }],
            },
            Opt {
                label: "Clear your tab (30 scrip)",
                hint: "Costs 30 scrip.",
                req: &[Req::Scrip(30)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(30),
                    Eff::Cloak(3),
                    Eff::Log(
                        Tone::Good,
                        "He crosses out your name, and then crosses it out again.",
                    ),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Auditor Hesper Coyle",
        sub: "Meridian Concord auditor",
        desc: "A bureaucrat with a clipboard and a sealed lunchbox; she counts the living more carefully than the dead.",
        effect: "Quest chain: accept the audit (stage 1), bring a nutrient brick (stage 2), deliver a Flesh trophy for a dermal plate and Fact 144.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Accept the audit",
                hint: "She needs field rations counted.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Stage(1),
                    Eff::Log(
                        Tone::Story,
                        "Bring a nutrient brick to the field kit. Tick, tick.",
                    ),
                ],
            },
            Opt {
                label: "Hand over a nutrient brick",
                hint: "Needs a nutrient brick.",
                req: &[Req::Stage(1), Req::Item(Match::Food)],
                once: Once::Never,
                eff: &[
                    Eff::Take(Match::Food),
                    Eff::Stage(2),
                    Eff::Scrip(Dice::d(12)),
                ],
            },
            Opt {
                label: "Deliver the audit trophy",
                hint: "Needs a Flesh trophy.",
                req: &[Req::Stage(2), Req::Trophy(Tag::Flesh)],
                once: Once::Never,
                eff: &[
                    Eff::TakeTrophy(Tag::Flesh),
                    Eff::Give("implant_dermal_plate"),
                    Eff::Fact(144),
                    Eff::Gone,
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Bell-warden Tove Askew",
        sub: "Rustchoir bell-warden",
        desc: "A bell-ringer with a gilded brass cap who lost his tower to cable weavers and wants the nest burned out.",
        effect: "Quest: clear the cable-weaver nest (a fight with a Cable Weaver) for 2d30 scrip and Fact 145; the contact then leaves. Or a blessing heals the party once.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Take the contract and go to the nest",
                hint: "Fight the weavers.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Stage(1),
                    Eff::Log(Tone::Story, "The bells go quiet as you descend."),
                    Eff::Fight {
                        foes: &[FoeSpec::Group(19)],
                        after: 0,
                    },
                ],
            },
            Opt {
                label: "Ask for a blessing",
                hint: "Heal the party.",
                req: &[],
                once: Once::Hero,
                eff: &[
                    Eff::Heal(Who::All, Dice::d(6)),
                    Eff::Log(Tone::Good, "He rings a single note over your heads."),
                ],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(2, 30)),
            Eff::Fact(145),
            Eff::Gone,
            Eff::Log(
                Tone::Good,
                "The tower bell rings for the first time in years.",
            ),
        ]],
    },
    Scenario {
        name: "Iseult Grave",
        sub: "Wickless threadwright",
        desc: "A quiet threadwright who writes sigils in soot on the inside of her coat; she wants a bypass rig to free a sealed chapel's threads.",
        effect: "Quest chain: accept, hand over a bypass rig, then collect a chip of overwrite and Fact 147.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Accept her errand",
                hint: "Find her a bypass rig.",
                req: &[Req::Stage(0)],
                once: Once::Tile,
                eff: &[
                    Eff::Stage(1),
                    Eff::Log(
                        Tone::Story,
                        "Threads do not like locks. Bring the rig; she will do the rest.",
                    ),
                ],
            },
            Opt {
                label: "Hand over a bypass rig",
                hint: "Needs a bypass rig.",
                req: &[Req::Stage(1), Req::Item(Match::Named("Bypass rig"))],
                once: Once::Never,
                eff: &[Eff::Take(Match::Named("Bypass rig")), Eff::Stage(2)],
            },
            Opt {
                label: "Collect her payment",
                hint: "A chip of overwrite.",
                req: &[Req::Stage(2)],
                once: Once::Never,
                eff: &[Eff::Give("chip_overwrite"), Eff::Fact(147), Eff::Gone],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Debt-runner Mercy Lune",
        sub: "Pale Ledger courier",
        desc: "A courier with a tie of red wire and a borrowed face, who wants proof that a debtor who skipped interest is finished.",
        effect: "Quest: bring a Flesh trophy for 2d25 scrip and Fact 148. Or pay 40 scrip to be forgotten (the contact leaves).",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Deliver a Flesh trophy",
                hint: "Needs a Flesh trophy.",
                req: &[Req::Trophy(Tag::Flesh)],
                once: Once::Tile,
                eff: &[
                    Eff::TakeTrophy(Tag::Flesh),
                    Eff::Scrip(Dice::nd(2, 25)),
                    Eff::Fact(148),
                    Eff::Log(Tone::Loot, "She counts the payment twice and tips her hat."),
                ],
            },
            Opt {
                label: "Pay her to forget your name (40 scrip)",
                hint: "Costs 40 scrip.",
                req: &[Req::Scrip(40)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(40),
                    Eff::Gone,
                    Eff::Log(
                        Tone::Info,
                        "She writes nothing down. That is somehow worse.",
                    ),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Corporal Teodor Mink",
        sub: "Pale Ledger deserter",
        desc: "A former Concord patrolman with a dog-tag he keeps turning over; he will fight for you until he finds a better offer.",
        effect: "Ally: turncoat fighter, 10 HP, d6 damage, armour d4, stays 3 fights. Hiring costs 35 scrip.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Hire him for 35 scrip",
                hint: "Costs 35 scrip.",
                req: &[Req::Scrip(35)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(35),
                    Eff::Ally(CompSpec {
                        name: "Teodor Mink",
                        hp: 10,
                        dmg: Dice::d(6),
                        armor: 4,
                        kind: CompanionKind::Turncoat,
                        fights: 3,
                    }),
                ],
            },
            Opt {
                label: "Ask why he deserted",
                hint: "Hear his story.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Log(
                        Tone::Story,
                        "The dog-tag belongs to a man who was not dead yet.",
                    ),
                    Eff::Luck(Who::Leader, 1),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Wren-7",
        sub: "Hush-touched scout drone",
        desc: "A Concord scout drone with a spiral scratched into its casing that is not in any manual; it hums when the lights dim.",
        effect: "Ally: drone, 7 HP, d4 damage, reveals doors and flees from monsters; stays 4 fights. Costs 45 scrip. Or let it scan your pack (Focus test).",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Buy Wren-7 (45 scrip)",
                hint: "Costs 45 scrip.",
                req: &[Req::Scrip(45)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(45),
                    Eff::Ally(CompSpec {
                        name: "Wren-7",
                        hp: 7,
                        dmg: Dice::d(4),
                        armor: 0,
                        kind: CompanionKind::Drone,
                        fights: 4,
                    }),
                ],
            },
            Opt {
                label: "Let it scan your pack",
                hint: "Focus test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 12,
                    pass: &[
                        Eff::Log(Tone::Good, "It finds a patch stim you forgot you had."),
                        Eff::Give("patch_stim"),
                    ],
                    fail: &[
                        Eff::Log(Tone::Bad, "The spiral flares. Your sight stutters."),
                        Eff::Cond(Who::Ctx, Condition::Glitched),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Ondra Pim",
        sub: "Meridian Concord ward",
        desc: "A soft-spoken auditor's ward with a bruised hand and a stolen Concord ledger, who needs an escort through the lower gates.",
        effect: "Ally: client, 9 HP, d4 damage; she must survive until the sector boss falls. Free to take. Or read the ledger for Fact 149 and +1 Luck.",
        tiers: (3, 4),
        enter: &[],
        options: &[
            Opt {
                label: "Take her as your client",
                hint: "She travels with you.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Ally(CompSpec {
                    name: "Ondra Pim",
                    hp: 9,
                    dmg: Dice::d(4),
                    armor: 0,
                    kind: CompanionKind::Client,
                    fights: 0,
                })],
            },
            Opt {
                label: "Read the stolen ledger",
                hint: "Learn what she stole.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Fact(149),
                    Eff::Luck(Who::Leader, 1),
                    Eff::Log(
                        Tone::Story,
                        "Every name in it is someone the Concord has already sold.",
                    ),
                ],
            },
        ],
        afters: &[],
    },
    // ---- Tiers 4–5 -------------------------------------------------------------------------
    Scenario {
        name: "Null-Hand Benedek",
        sub: "Hush croupier",
        desc: "A croupier whose hands are the colour of cooled glass, whose dice land on faces no die has; he bets on your memories, not your scrip.",
        effect: "Gamble: wager 30 scrip on a d6 (1–2 lose it and gain Static; 3–4 get it back; 5–6 win 3d30). Or wager a memory: Grit test, Focus +1 or −1.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Wager 30 scrip",
                hint: "Costs 30 scrip.",
                req: &[Req::Scrip(30)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(30),
                    Eff::Roll {
                        die: 6,
                        rows: &[
                            (
                                2,
                                &[
                                    Eff::Log(
                                        Tone::Bad,
                                        "The die shows a face that has never existed. Static crawls up your neck.",
                                    ),
                                    Eff::Cond(Who::Leader, Condition::Static),
                                ],
                            ),
                            (4, &[Eff::Scrip(Dice::d(30))]),
                            (6, &[Eff::Scrip(Dice::nd(3, 30))]),
                        ],
                    },
                ],
            },
            Opt {
                label: "Wager a memory",
                hint: "Grit test, DR 13.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Grit,
                    dr: 13,
                    pass: &[Eff::Stat(Who::Ctx, Ability::Focus, 1), Eff::Fact(150)],
                    fail: &[
                        Eff::Stat(Who::Ctx, Ability::Focus, -1),
                        Eff::Log(Tone::Bad, "You cannot remember what you bet."),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Cassander Finch",
        sub: "Pale Ledger loan-broker",
        desc: "A dapper broker who takes your shadow as collateral and tips his hat when the bargain is done; his cuff-links are coins that drink the light.",
        effect: "Bargain: Focus test, DR 13. Pass gains 3d30 scrip and +1 Luck; fail costs 25 scrip and Static. Or borrow d40 scrip (Fact 151).",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Strike the bargain",
                hint: "Focus test, DR 13.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 13,
                    pass: &[Eff::Scrip(Dice::nd(3, 30)), Eff::Luck(Who::Ctx, 1)],
                    fail: &[
                        Eff::Pay(25),
                        Eff::Cond(Who::Ctx, Condition::Static),
                        Eff::Log(Tone::Bad, "He tips his hat. The shadow stays with him."),
                    ],
                }],
            },
            Opt {
                label: "Borrow at a friendly rate",
                hint: "Interest accrues at the next fight.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Scrip(Dice::d(40)),
                    Eff::Fact(151),
                    Eff::Log(Tone::Danger, "The interest is noted. It will be collected."),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Pilgrim-broker Ysa Thorne",
        sub: "Wickless pilgrim",
        desc: "She sells pilgrimages: she will carry your hopes down the Gloam for a day, in exchange for a name you remember.",
        effect: "Gamble: pay 20 scrip for a d6 pilgrimage (1–2 lose a random item; 3–4 full heal; 5–6 a ward and +2 Luck). Or a Focus test to bless a sigil.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Pay a pilgrim's fee (20 scrip)",
                hint: "Costs 20 scrip.",
                req: &[Req::Scrip(20)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(20),
                    Eff::Roll {
                        die: 6,
                        rows: &[
                            (
                                2,
                                &[
                                    Eff::LoseRandom(Who::Leader),
                                    Eff::Log(
                                        Tone::Bad,
                                        "She keeps something of yours for the road.",
                                    ),
                                ],
                            ),
                            (
                                4,
                                &[
                                    Eff::HealFull(Who::Leader),
                                    Eff::Log(Tone::Good, "The road is kind for one day."),
                                ],
                            ),
                            (6, &[Eff::Ward, Eff::Luck(Who::Leader, 2)]),
                        ],
                    },
                ],
            },
            Opt {
                label: "Ask her to bless a sigil",
                hint: "Focus test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 12,
                    pass: &[
                        Eff::Stat(Who::Ctx, Ability::Focus, 1),
                        Eff::Log(Tone::Good, "The sigil hums in your hands like a bell."),
                    ],
                    fail: &[
                        Eff::Cond(Who::Ctx, Condition::Glitched),
                        Eff::Log(Tone::Bad, "The blessing slides off the sigil."),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Armourer Gunnar Scree",
        sub: "Rustchoir armourer",
        desc: "A barrel-chested armourer who welds rivets in a bell-tower forge; he will grind a suit down and rebuild it into something worth wearing.",
        effect: "Upgrade: armour and 50 scrip for a ceramic shell; armour and 120 scrip for an aegis suit; an edged weapon and 20 scrip for a monoblade.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Refit armour (50 scrip)",
                hint: "Needs armour and 50 scrip.",
                req: &[Req::Scrip(50), Req::Item(Match::Armor)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(50),
                    Eff::Take(Match::Armor),
                    Eff::Give("ceramic_shell"),
                ],
            },
            Opt {
                label: "Rebuild armour (120 scrip)",
                hint: "Needs armour and 120 scrip.",
                req: &[Req::Scrip(120), Req::Item(Match::Armor)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(120),
                    Eff::Take(Match::Armor),
                    Eff::Give("aegis_suit"),
                ],
            },
            Opt {
                label: "Reforge an edged weapon (20 scrip)",
                hint: "Needs an edged weapon and 20 scrip.",
                req: &[Req::Scrip(20), Req::Item(Match::Edged)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(20),
                    Eff::Take(Match::Edged),
                    Eff::Give("monoblade"),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Sigil-binder Iris Teague",
        sub: "Wickless chip-binder",
        desc: "She lays her threads over a bench of humming glass, swapping any sigil-chip for another if you can pay the threading fee.",
        effect: "Chip trade: a chip and 20 scrip for a pocket void chip. Or a gamble: a chip for a conjured construct chip on a Focus test (DR 14); failing Hurts (d6).",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Trade a chip for a pocket void (20 scrip)",
                hint: "Needs a chip and 20 scrip.",
                req: &[Req::Scrip(20), Req::Item(Match::Chip)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(20),
                    Eff::Take(Match::Chip),
                    Eff::Give("chip_pocket_void"),
                ],
            },
            Opt {
                label: "Gamble a chip on a conjured construct",
                hint: "Needs a chip. Focus test, DR 14.",
                req: &[Req::Item(Match::Chip)],
                once: Once::Never,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 14,
                    pass: &[Eff::Take(Match::Chip), Eff::Give("chip_conjure_construct")],
                    fail: &[
                        Eff::Hurt(Who::Ctx, Dice::d(6)),
                        Eff::Log(Tone::Bad, "The thread burns back through your hand."),
                    ],
                }],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Lumen-tapper Wexford Hale",
        sub: "Meridian Concord technician",
        desc: "A calm technician with a lumen-tap needle through his cheek; he grafts anything the Concord has licensed, provided the invoice clears.",
        effect: "Implant installation: hemal pump for 100 scrip, targeting eye for 150 scrip. Or an arc conduit on credit, which takes a Static curse.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Graft a hemal pump (100 scrip)",
                hint: "Costs 100 scrip.",
                req: &[Req::Scrip(100)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(100),
                    Eff::Give("implant_hemal_pump"),
                    Eff::Log(Tone::Good, "Your heart beats a little more stubbornly."),
                ],
            },
            Opt {
                label: "Graft a targeting eye (150 scrip)",
                hint: "Costs 150 scrip.",
                req: &[Req::Scrip(150)],
                once: Once::Never,
                eff: &[
                    Eff::Pay(150),
                    Eff::Give("implant_targeting_eye"),
                    Eff::Log(Tone::Good, "Everything has a faint red outline now."),
                ],
            },
            Opt {
                label: "Graft an arc conduit on credit",
                hint: "Takes a Static curse.",
                req: &[],
                once: Once::Tile,
                eff: &[
                    Eff::Cond(Who::Leader, Condition::Static),
                    Eff::Give("implant_arc_conduit"),
                    Eff::Log(
                        Tone::Danger,
                        "The invoice says the balance will be collected later.",
                    ),
                ],
            },
        ],
        afters: &[],
    },
    Scenario {
        name: "Warden Corporal Brisk Adair",
        sub: "Meridian Concord warden",
        desc: "A corporal in a clean suit who offers a warrant for the lower gates; his smile is wide enough to count his teeth.",
        effect: "Treachery: accept the warrant for an override key and a 30 scrip bond, or slip his cordon (Reflex DR 12); failing sends him to fight (16 HP, d8). Victory pays 3d30 scrip.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Accept the warrant (30 scrip bond)",
                hint: "Costs 30 scrip.",
                req: &[Req::Scrip(30)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(30),
                    Eff::Give("override_key"),
                    Eff::Log(
                        Tone::Info,
                        "He signs the warrant in a hand that has never been wrong.",
                    ),
                ],
            },
            Opt {
                label: "Slip his cordon",
                hint: "Reflex test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Reflex,
                    dr: 12,
                    pass: &[
                        Eff::Log(
                            Tone::Good,
                            "You slip past the cordon. Nobody counts the gaps.",
                        ),
                        Eff::Gone,
                    ],
                    fail: &[
                        Eff::Log(Tone::Danger, "He calls the cordon in with one word."),
                        Eff::Fight {
                            foes: &[FoeSpec::SelfContact {
                                hp: 16,
                                armor: 6,
                                attack: "Warrant baton",
                                dmg: Dice::d(8),
                            }],
                            after: 0,
                        },
                    ],
                }],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(3, 30)),
            Eff::Give("phoenix_stim"),
            Eff::Log(
                Tone::Loot,
                "The warrant in his pocket is worth more than his life.",
            ),
        ]],
    },
    Scenario {
        name: "Penitent Hask",
        sub: "Rustchoir penitent",
        desc: "A barefoot penitent with a rope of burnt bells who begs to bless your blades; when you refuse, the bells begin to ring by themselves.",
        effect: "Ambush: a Focus test (DR 12) to let him bless your blades; failing rings the bells and a Rune Sentinel fights you. Or pay 60 scrip to stop the ringing.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Let him bless your blades",
                hint: "Focus test, DR 12.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 12,
                    pass: &[
                        Eff::Luck(Who::Ctx, 1),
                        Eff::Log(Tone::Good, "Your blades hum in tune with the bells."),
                    ],
                    fail: &[
                        Eff::Log(
                            Tone::Danger,
                            "The bells ring, and the choir climbs out of the pipes.",
                        ),
                        Eff::Fight {
                            foes: &[FoeSpec::Group(26)],
                            after: 0,
                        },
                    ],
                }],
            },
            Opt {
                label: "Pay him to stop the ringing (60 scrip)",
                hint: "Costs 60 scrip.",
                req: &[Req::Scrip(60)],
                once: Once::Tile,
                eff: &[
                    Eff::Pay(60),
                    Eff::Gone,
                    Eff::Log(Tone::Info, "The bells fall silent. He does not thank you."),
                ],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(2, 25)),
            Eff::Fact(155),
            Eff::Log(
                Tone::Good,
                "Hask touches your forehead with a burnt bell and says your name.",
            ),
        ]],
    },
    Scenario {
        name: "Herald Vey-Unsung",
        sub: "Hush herald",
        desc: "A tall singer whose throat is an open lumen tap; she offers a sip of her silence and a seat in the Hush choir.",
        effect: "Treachery: Grit test (DR 13) to accept her silence (+2 Luck, Fact 157). Failing takes Hush venom and sends her to fight (20 HP, d10). Victory pays 3d30 scrip.",
        tiers: (4, 5),
        enter: &[],
        options: &[
            Opt {
                label: "Accept her silence",
                hint: "Grit test, DR 13.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Grit,
                    dr: 13,
                    pass: &[
                        Eff::Log(Tone::Story, "You hear nothing, and understand everything."),
                        Eff::Luck(Who::Ctx, 2),
                        Eff::Fact(157),
                    ],
                    fail: &[
                        Eff::Cond(Who::Ctx, Condition::HushVenom),
                        Eff::Fight {
                            foes: &[FoeSpec::SelfContact {
                                hp: 20,
                                armor: 6,
                                attack: "Silent chord",
                                dmg: Dice::d(10),
                            }],
                            after: 0,
                        },
                    ],
                }],
            },
            Opt {
                label: "Ask her to sing the Heartwell's name",
                hint: "Focus test, DR 14.",
                req: &[],
                once: Once::Tile,
                eff: &[Eff::Test {
                    who: Who::Leader,
                    ab: Ability::Focus,
                    dr: 14,
                    pass: &[
                        Eff::Fact(158),
                        Eff::Give("chip_dread_static"),
                        Eff::Log(Tone::Story, "The name is a door. You now know where it is."),
                    ],
                    fail: &[
                        Eff::Cond(Who::Ctx, Condition::Static),
                        Eff::Log(Tone::Bad, "The name gets in and stays."),
                    ],
                }],
            },
        ],
        afters: &[&[
            Eff::Scrip(Dice::nd(3, 30)),
            Eff::Gone,
            Eff::Log(Tone::Loot, "Her choir's last coins are warm to the touch."),
        ]],
    },
];
