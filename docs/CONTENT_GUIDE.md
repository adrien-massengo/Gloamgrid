# Content authoring guide (for implementers)

Read `docs/DESIGN.md` first (world, factions, sectors, terminology). All content is **original**:
never reuse names, characters, creatures or scenarios from any existing game, tabletop product,
film or novel. Write fresh premises. Names are two-ish words, evocative,
unique. Tone: grim, wry, compact. Each description is 1–2 sentences, concrete and visual.

## What to edit (one agent = one file; never touch other files)
- `crates/gloam_core/src/bestiary.rs`  — `MONSTERS`, `BOSSES` (keep the framework above them intact)
- `crates/gloam_core/src/sites.rs`     — `SITES: &[Scenario]`
- `crates/gloam_core/src/contacts.rs`  — `CONTACTS: &[Scenario]`
- `crates/gloam_core/src/treasure.rs`  — `CATALOG` entries (+ keep `catalogue_is_valid` test passing)
Interfaces: read `scenario.rs` (Eff / Req / Opt / Scenario, authoring rules in the module docs),
`items.rs` (constructors `melee`, `ranged`, `armor`, `chip`, `healing`, `implant`, `shield_cell`),
`bestiary.rs` (Special list, Tag), `hero.rs` (Condition, CompanionKind).

## Validate (the only checks you need)
`cargo test -p gloam_core --lib` — includes data validators (`catalogue_is_valid`, `tables_are_complete`,
`scenario_data_is_valid`). Fix every failure. Do not edit validators to make them pass.

## Balance reference
Heroes start with 7–12 HP, abilities −3..+4, d20 tests vs DR 12 (traps/tests usually DR 10–14).
Scrip: stims 20–60, weapons 10–150, armor 50–200, implants 90–200; a sector pays roughly 150–300.
Sector 1 monsters: 2–7 HP, d4–d6 damage. Sector 2: 5–10 HP, d6. Sector 3: 8–14 HP, d6–d8.
Sector 4: 12–18 HP, d8. Sector 5: 16–26 HP, d8–d10. Bosses: 12–30 HP, d8–d12, armor d6–d10.
Armor dice d2/d4/d6/d8 (never above d8 except Phased bosses). Group sizes via `quantity` dice.
Trap damage: d6–d10 (sector 1–3), up to 2d6 later; always allow a test or a trade-off.

## Scenario design rules
Every scenario must have real consequences (damage, loot, conditions, fights, allies, shops, stat
changes, facts). Mix risk/reward. Prefer choices over mandatory damage. Provide a sensible exit
(code 0 "Leave" is added automatically). Effects that hand off phases (`Fight`, `Boss`, `Shop`)
must be last in their list. Use `Once::Tile` for one-shot options, `Once::Hero` for per-character.
Keep `enter` empty for pure choice scenes; set `Eff::Resolve` after a one-shot payoff so the site
is used up. Tiers (min,max) spread across sectors 1–5; ~8 scenarios per sector minimum.

### Site mix (40): ~8 traps/hazards (mandatory enter effect with tests), ~8 boons/shrines/heal
stations, ~8 loot caches/puzzles/gambles, ~6 fights/ambushes, ~5 cyberware/implant/chip stations,
~5 story-flavoured faction sites (use `Eff::Fact`). Subtitle (`sub`) = a 1–2 word kind ("Trap", "Cache"...).
### Contact mix (36): ~8 traders (`Eff::Shop` with `random` extra goods and per-trader themes),
~8 quest-givers (stage/fact chains: fetch an item (`Match`) or a trophy (`Tag`), kill/clear, deliver),
~5 recruitable allies (`Eff::Ally`), ~5 gamblers/fixers (risk/reward tests, bargains with `Ability::Focus`),
~5 service providers (healing, repair/upgrade armor-weapon via `Take`+`Give`, implant installation),
~5 hostile-or-treacherous (fights via `FoeSpec::SelfContact`, ambush). `sub` = role ("Rustchoir tinker").
Tie contacts to the five factions; no two contacts may share an offer.

## BINDING ID MAP (so parallel authors agree)
Ids are indices (0-based) in each table. Keep **this exact order**.

### Monsters (36). Block n (sector n, n=1..4) has `tiers = (n, n+1)`; block 5 has `tiers = (4, 5)`.
Set `BACKUP_MONSTER = 7` (Wardhound Drone). Tag in brackets.
S1: 0 Drain Rat Swarm [Swarm], 1 Sluice Leech [Flesh], 2 Gutter Wraith [Spirit], 3 Scrapper Kid [Flesh],
4 Pipe Eel [Flesh], 5 Lampfly Cloud [Swarm], 6 Rust Mite Brood [Swarm], 7 Wardhound Drone [Machine]
S2: 8 Slag Crawler [Flesh], 9 Conveyor Wight [Spirit], 10 Cinderbat [Flesh], 11 Chainhand Brute [Flesh],
12 Welder Drone [Machine], 13 Furnace Imp [Spirit], 14 Ingot Golem [Machine], 15 Overseer Husk [Hushborn]
S3: 16 Sentry Turret [Machine], 17 Redaction Specter [Spirit], 18 Vat Reject [Flesh], 19 Cable Weaver [Machine],
20 Lockstep Guard [Machine], 21 Archivist Automaton [Machine], 22 Whisper Terminal [Hushborn], 23 Glitch Hound [Machine]
S4: 24 Glass Acolyte [Spirit], 25 Conduit Serpent [Flesh], 26 Rune Sentinel [Machine], 27 Choir Drone [Machine],
28 Gloam Moth [Swarm], 29 Votive Construct [Machine], 30 Hollow Pilgrim [Hushborn], 31 Lumen Leech [Flesh]
S5: 32 Hushborn Thrall [Hushborn], 33 Echo Double [Spirit], 34 Marrow Engine [Machine], 35 Static Maw [Hushborn]
Specials: use a spread of existing `Special`s that fit each creature (e.g. Glitch Hound → HardToHit / HitDr;
Sentry Turret → EnergyShield; Lockstep Guard → WeakPoint; Static Maw → StaticHit; Echo Double → DefendWithFocus;
Whisper Terminal → Glitch; Hollow Pilgrim → Negotiable; Lumen Leech → Contagion; Overseer Husk → Shriek ...).
Every special in the enum should be used at least once across monsters+bosses.
### Bosses (10), `tier = id/2 + 1`
0 Brineheart the Sump Mother, 1 Tollkeeper Nine (Concord enforcement frame), 2 Cornelius Vatch the Slag Baron,
3 The Mothergear, 4 INDEX the Archivist, 5 Doctor Sable Quill (vat-surgeon), 6 Sister Lumen-of-Glass,
7 The Eternal Choir, 8 Warden-General Ravenna Holt (**Concord**; ending "Claimed"), 9 The Hush Incarnate (ending "Severed").
### Catalogue keys (77) — `treasure.rs` must define exactly these keys
melee: shiv pipe_club monoblade arc_maul whisper_knife rebar_axe thermal_lance phase_blade(PhaseEdge)
 breach_hammer(BreachCharge 1) voltaic_baton
ranged: rivet_slinger scrap_pistol rivet_pistol rail_carbine coil_rifle flechette_gun arc_caster stunner_rifle
 needle_smg sunbeam_projector
armor: padded_coat plate_vest riot_harness scav_mail ceramic_shell wardweave_robe aegis_suit
shields: shield_cell_2 shield_cell_3 shield_cell_5
stims: patch_stim mend_stim rally_stim revive_stim phoenix_stim surge_stim brawn_stim reflex_stim focus_stim grit_stim
chips: chip_arc_lash chip_fluxspike chip_null_lance chip_solar_sear chip_swarm_script chip_dread_static chip_dislocate
 chip_lantern_ward chip_overwrite chip_conjure_construct chip_glamour_mask chip_pocket_void
implants: implant_reflex_weave implant_muscle_lattice implant_cortex_lens implant_dermal_plate implant_pain_governor
 implant_arc_conduit implant_hemal_pump implant_targeting_eye
tools: access_chit override_key bypass_rig scout_drone lumen_lens servo_gauntlets phase_soles focus_tab deep_focus_tab
 rapport_patch second_breath_coil ghostcloak threat_codex nutrient_brick salvage_scrap(value 5) salvage_relic(60) salvage_core(100)
Catalogue `shop: true` for everything except second_breath_coil, deep_focus_tab, phoenix_stim,
sunbeam_projector, aegis_suit, salvage_* (those are treasure/reward only).
