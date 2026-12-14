# Changelog

## 1.1.0 — Mobile & Polish Update
**Verification status (honest)**: `cargo fmt/check/clippy/test` for the workspace pass (incl. a 150-seed bot simulation and
loading a v1.0.0 save fixture); the Windows release build was smoke-run with the screenshot autopilot. Phone layouts were
checked only as **desktop-simulated** phone-sized windows. The ARM64 APK builds, is signed with the same debug certificate
as 1.0.0 (update-compatible; versionCode 10100) — but it has **not been run on any Android device or emulator** (the local
emulator image failed to boot). Treat the Android build as untested at runtime. Audio and balance are automated/provisional.
**Mobile interface (the headline change)**
- Adaptive layout system (`layout.rs`): portrait *Phone* layout (phones, portrait tablets, narrow windows) and
  *Wide* layout (landscape/desktop) with a compact variant for landscape phones. Scale is derived from the real
  window size; touch controls are at least 48 dp on phones; safe-area insets are respected.
- Exploration: large pannable/zoomable map (drag to pan, pinch or wheel to zoom, recentre button, automatic
  follow), tap-to-move along explored passages, big door hit areas, optional on-screen movement pad,
  contextual action buttons and a bottom nav (Bag / Crew / Log / Menu) in thumb reach.
- Combat: enemy cards with HP bars and target marker, tabbed action panel (Attack / Sigils / Items / Escape),
  explanations for disabled actions, last-action feedback strip, hit flash and floating numbers.
- Inventory: item cards with kind and equipped state, filters, detail sheet, equipment comparison in shops,
  confirmation for drops, valuable sales and abandoning a run.
- Character creation: step-by-step flow (crew & rules → each delver → review), archetype cards, on-screen
  keyboard for names (random names kept), plus desktop typing.
- Menus, settings, help, records and credits rebuilt for small screens; Android Back closes the topmost panel
  and never exits or loses progress; portrait and landscape both supported.
- Tap-vs-drag discrimination: scrolling, panning and pinching never trigger buttons.
- Accessibility/comfort: separate text size, readable sans font option (Atkinson Hyperlegible), reduce motion,
  screen-shake and flash toggles, fast combat, separate music/effects volume.
**Presentation**: redrawn hero silhouettes per archetype, new Sentry Turret and Archivist Automaton, more varied
contact portraits, status-effect icons, five sector music themes with crossfades, new UI/heal/crit sounds.
**Balance (provisional, bot-simulated)**: packs and bosses scale to crew size (solo/duo), small crews start sturdier,
a short breather heals survivors after won fights, starter kits gain a healing item / armour for weaker archetypes.
Bot results at 300 seeds: 3-crew win rate Rookie 35% / Veteran 31% / Gridbound 19%; solo runs remain very hard.
**Saves**: format unchanged and 1.0.0 saves load (fixture test); saves keep a `.bak`, unreadable saves are
preserved, not deleted.
**Licensing**: source `MIT OR Apache-2.0`, creative content `CC BY 4.0`, name/logo reserved — see docs/LICENSING.md.

## 1.0.0
First release of Gloamgrid: five sectors, 36 monsters, 10 bosses, 40 sites, 36 contacts, 77 items,
six archetypes, implants, shield cells, two endings, procedural art and synthesized audio,
Windows x64 and Android ARM64 (debug-signed APK for sideloading).
