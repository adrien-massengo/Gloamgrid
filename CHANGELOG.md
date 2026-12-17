# Changelog

## 1.1.1 — Android landscape hotfix
**Fixed**: in landscape on Android (and any short window) buttons and text ran past the bottom of the screen and could
not be reached; portrait was fine.
- **Root cause**: every full-screen container used `height: 100%` with the default flex `min-height: auto`, so a
  screen whose content was taller than the viewport grew the *whole UI* taller than the window (measured: 721 units in
  a 640-unit window) and pushed controls off-screen with nothing to scroll. Landscape phones have ~360 units of
  height against 48-unit touch controls, so side panels (party + actions), enemy cards, scene choices and menus overflowed.
  Desktop never showed it because desktop controls are 34 units and windows are tall.
- **Android Back works on Android 13+**: it arrives as a logical `BrowserBack` key with an unidentified physical key, which the game
  previously ignored (found during emulator testing). Back closes the topmost panel and never exits the app.
- Fix: all root/screen containers may shrink to the viewport (`min-height: 0`, clipped); secondary regions scroll.
- Landscape phones get a purpose-built compact layout: ~360-unit canvas at scale >= 1.0 (so 48 units = a true >= 48 dp
  target), two/three-column party chips, an actions panel that scrolls on its own, scene choices and combat tabs in the
  side panel, hints and tips moved out of the map column, full-screen sheets for bag/crew/pause/settings/help,
  scrolling main menu and enemy arena, scrolling hero-card row in the wide creation screen (tablets).
- Portrait and desktop layouts keep their previous design (combat header and tall enemy cards also stop overflowing
  on short portrait phones).
- New developer tooling: layout audit (`GLOAMGRID_AUTOPILOT` now reports controls that are off-screen or clipped by a
  non-scrolling ancestor to `layout-report.txt`), `GLOAMGRID_TOUCH=1` and `GLOAMGRID_INSETS=l,t,r,b` desktop simulation
  switches, `build-android.ps1 -Abi x86_64` for emulator-only dev APKs (written to `dist-dev/`, never a release artifact).
- Version 1.1.1, Android versionCode 10101 (same package and signing identity; installs over 1.1.0).
**Verification**: see docs/PUBLICATION_CHECKS.md ("v1.1.1 verification") for exactly what was and was not run on Android.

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
