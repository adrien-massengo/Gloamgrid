# Publication checks (v1.1.0)

These are good-faith, automated/desktop-research checks by the development team (an AI-assisted workflow). They are **not**
professional legal or trademark clearance.

## Name screening ("Gloamgrid")
Web search (general web, GitHub, Steam, itch.io, Google Play) found **no exact "Gloamgrid"** use. Near names seen:
Gloom Grid (a small itch.io puzzle game), GlowGrid 2 (TapTap), Gloamvault (itch.io dungeon crawler), Gloamfall, Gloomgrave,
Gloamryn, and several unrelated "GLOAM*" word marks (one reportedly in software class 42, unrelated to games).
Official trademark registries (USPTO, EUIPO/TMview, WIPO Global Brand Database, INPI) are interactive or blocked to automated
fetches and were **not** checked. No material conflict was found among what could be checked; the name is only *reserved*
as the project's identity — no trademark is claimed or registered. If a conflict is reported the name can be changed in a
later release.

## Originality
All names, text, art (procedural) and audio (synthesized) are original; no third-party game assets or text were imported;
no generative-AI imagery and no paid assets were used (see `ASSET_PROVENANCE.md`). The repository contains no material from
any other project of the owner.

## Security and privacy audit
- Git history (2 commits at audit time), tags, branches: searched for credentials, tokens, private keys, keystores, home-directory
  paths, e-mail addresses and references to unrelated projects — none found in tracked files. The author identity in commits is
  the GitHub account name with its noreply address.
- GitHub Actions: no workflow runs or artifacts exist. Releases: only v1.0.0; its binaries were scanned for local user paths
  (none; build scripts remap source paths). Auto-generated source archives contain only tracked files.
- Android signing: the APK is signed with the standard Android **debug** key only (no production key exists in the repo).
- Not committed: `dist/`, `target/`, keystores, research material.
- Releases from v1.1.0 are built by `scripts/build-*.ps1` with path-prefix remapping.

## v1.1.1 verification (Android landscape hotfix)
Test environments are kept apart; nothing below is a physical-device result.

**Desktop simulation** (desktop build, `GLOAMGRID_WINDOW`, `GLOAMGRID_TOUCH=1`, simulated insets; autopilot layout audit that
flags essential controls outside the window and ignores controls reachable by scrolling): 0 violations at 640x360, 800x360,
844x390, 915x412 (landscape), 360x640, 360x800, 390x844, 412x915 (portrait), 1024x768, 1280x720. Screenshots were also checked by eye.
Unit tests: layout classification and the v1.0.0 save fixture pass. The 150-seed bot simulation was not re-run (no rules changed).

**x86_64 Android 14 emulator** (API 34, 1080x2340 @440 dpi, WHPX, software GL; dev APK `Gloamgrid-1.1.1-x86_64-dev.apk`, never released):
- The v1.1.0-style landscape defect was reproduced on the old build (controls clipped), and was absent on the new build.
- Startup, character creation (solo), exploration with the map, a contact scene, Settings, the inventory modal, the Pause menu: all content reachable in landscape.
- Rotation landscape -> portrait -> landscape kept the game state; both layouts correct.
- Android Back: found **not working** on Android 13+ (the key is dispatched as a logical `BrowserBack` with an unidentified physical key); fixed in `ui.rs`;
  afterwards Back closed the inventory modal, then the pause menu, and never exited the app.
- Home then relaunch resumed the same state; the saved expedition persisted over force-stop and relaunch.
- Logcat: no FATAL / panic / SIGSEGV; only winit "TODO InsetsChanged" warnings.
- Not exercised on the emulator with the final build: combat, merchant (these were reached only in the desktop audit), map pinch/pan gestures, the naming keyboard.

**Not tested:** ARM64 execution (emulator or device), any physical device, an in-place upgrade over v1.1.0 (the signing certificate is
identical to v1.1.0, versionCode 10101 > 10100), a real on-screen keyboard, and gamepads on Android.

**Artifact checks:** APK package `app.gloamgrid.delver`, versionName 1.1.1, versionCode 10101, minSdk 26, ABI arm64-v8a only,
debug certificate SHA-256 `73a0acbe...5b13` (same as v1.1.0). No local user paths or credentials were found in the APK native
library or the Windows exe. The Windows ZIP opens, and the extracted exe ran the autopilot to completion and wrote a save.
