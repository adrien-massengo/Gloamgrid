# Gloamgrid — instructions for Claude Code sessions

## Objective
Ship a complete, polished, original fantasy-cyberpunk dungeon crawler in Rust + Bevy for
**Windows x64** and **Android ARM64**. Claude is the autonomous lead developer with full creative
and technical authority. Do not stop at plans; continue from `docs/PROGRESS.md`.

## Identity
Name **Gloamgrid**. Setting: the megacity Kethra built over the Gloam lattice; lumen magic; the Hush
corruption; five sectors (Sump Terraces, Foundry Veins, Archive Annex, Lattice Cathedral, Heartwell).
Android package `app.gloamgrid.delver`; Windows binary `gloamgrid`; save dir namespace `Gloamgrid`.
World, terms and art direction: `docs/DESIGN.md`.

## Stack
Rust 1.100.1 (`rust-toolchain.toml`), Bevy `=0.20.1` (`2d`,`ui`,`bevy_audio`,`wav`), `rust-lld` on Windows,
`cargo-ndk` + Gradle GameActivity project in `android/`. Local tool paths: see **Storage** below (`.local/env.ps1`).

## Architecture boundaries
- `crates/gloam_core` — ALL rules, content, state, RNG, saves. **No Bevy.** The UI reads `Game` and submits `Action`s.
- `crates/gloam_assets` — procedural sprites + synthesized audio (pure Rust).
- `crates/gloam_game` — Bevy presentation only. `lib.rs` (`#[bevy_main]`) is shared by desktop and Android.
- Content is typed data: `bestiary.rs`, `treasure.rs`, `sites.rs`, `contacts.rs` (interpreted by the scenario engine in `scenario.rs`; spec in `docs/CONTENT_GUIDE.md`).
- All randomness goes through the seeded `Rng` stored in `Game`.

## Commands
```
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace             # rules, scenario validation, 150-seed bot simulation, audio/sprites
cargo clippy --workspace --all-targets
cargo run -p gloam_game            # desktop dev run
cargo run -p gloam_assets --example dump -- <category>   # PNG contact sheets in target/art
scripts/build-windows.ps1 / scripts/build-android.ps1    # release packaging -> dist/
```

## Testing policy
Proportional. Test rules, scenarios (data validator + play-every-option test), combat, dungeon
connectivity, saves; the bot simulation is the regression net. Don't re-run unchanged checks, don't
clean the build cache, don't build Android after desktop-only UI edits.

## Delegation (model policy)
Lead: Sonnet (medium). Delegate well-defined work to Haiku (medium) via `.claude/agents/`:
`gloam-content`, `gloam-assets`; mechanical docs/search to `gloam-docs` (Haiku low); complex
interconnected logic, Bevy ECS, Android and persistent bugs to `gloam-engineering` (Sonnet medium).
Opus only for a narrow unresolved problem. Never let two agents edit the same file; give each agent
an objective, file boundary, interfaces, acceptance criteria and minimal validation.

## IP restrictions
All content, names, art and audio are original. Never import names, text, art or structure from
another game or franchise; never use generative-AI imagery or paid assets. Do not commit research
material, PDFs, keystores, secrets, `dist/`, `target/`. Keep `docs/ASSET_PROVENANCE.md` accurate.

## Git, licences and release policy
Repo `adrien-massengo/Gloamgrid`, branch `main`. Commit coherent units; push at milestones. Never
force-push or rewrite history; never move tags. As of v1.1.0 the repo is PUBLIC by the owner's explicit
authorisation (mandate for v1.1.0, applies only to this repo). Do not change visibility again without new
authorisation. **`adrien-massengo/Digital_Grotten` must never be modified, published or touched.**
Licences (see `docs/LICENSING.md`): code `MIT OR Apache-2.0`; creative content `CC BY 4.0`; the name
Gloamgrid, logo and icon-as-branding reserved; fonts OFL. Releases ship Windows ZIP + debug-signed APK +
`SHA256SUMS.txt` + `THIRD_PARTY_NOTICES.txt` (regenerate with the script). No storefront upload, paid
service or production signing key without separate authorisation. v1.0.0 was unlicensed/private.

## Responsive UI (v1.1)
`gloam_game/src/layout.rs` picks `Class::Phone` (portrait/narrow, 360-unit canvas, >=48dp touch targets),
`Class::Wide` (desktop/landscape) and `compact` (short landscape). Screens branch on `ctx.lay`/`Res<Layout>`,
never on platform. `gesture.rs` = tap-vs-drag guard, map pan/zoom, tap-to-move routes. `widgets.rs` = shared
components. Android back = `UiAct::Back`. Text size/font via `theme` statics driven by `Settings`.
Both orientations supported on Android (`fullSensor`). Safe-area insets come from `content_rect()` plus conservative
constants. Test layouts with `GLOAMGRID_WINDOW=WxH` + `GLOAMGRID_AUTOPILOT` + `GLOAMGRID_DATA_DIR` (+ `GLOAMGRID_TOUCH=1`, `GLOAMGRID_INSETS=l,t,r,b`;
desktop simulation only, not Android evidence).

## Storage and local environment (permanent preference)
- Development tools and substantial development files live on **D:**; C: is small (it has run critically low). Do not put
  substantial downloads, SDK/NDK/emulator images, AVDs, Gradle/Cargo caches, build output, screenshots or release packages on C:.
- Before downloading anything: check free space on C: and D:, **inspect the existing D: installs first** (SDK, NDK, emulator,
  AVDs, JDK, Gradle, Cargo) and reuse them; install new components only where missing, into the D: SDK.
  Never wipe/recreate existing AVDs; the old `avd_tmp` scratch folder is not disposable without asking.
- Machine-specific paths belong in the untracked `.local/env.ps1` (dot-source it; it sets `ANDROID_HOME`, `ANDROID_AVD_HOME`,
  `ANDROID_NDK_HOME`, `GRADLE_USER_HOME`, `CARGO_HOME`, `RUSTUP_HOME`, `CARGO_TARGET_DIR`, `TEMP`/`TMP`), not in tracked files,
  public docs or binaries. The debug keystore (`~/.android/debug.keystore`) stays where it is: it is the APK signing identity.
- Emulator: x86_64 `gloam_x86` AVD. Use `build-android.ps1 -Abi x86_64` (dev APK in `dist-dev/`); the release APK is ARM64.
  Stop only emulator processes you started (by PID).

## Responsive layout architecture (v1.1.1)
- `layout.rs` classes: `Phone` (portrait), `Wide`, and `Wide + compact` (landscape phone, h < 480 dp: ~360-unit canvas, scale >= 1).
- **Every full-screen/panel container needs `min_height: 0` (and `min_width: 0`)**: flex `min-height: auto` lets content grow the
  UI past the window (the v1.1.0 Android landscape defect). Secondary regions scroll (`scroll_col()`, `ScrollArea`); chrome is `flex_shrink: 0`.
- Landscape phones: `play.rs::compact_side` (party chips + scrolling actions), scene choices/combat tabs in the side panel,
  full-screen modals. Add new screens with the compact class in mind (<= ~334 usable units tall after insets).
- Regression procedure: the autopilot layout audit in `docs/BUILDING.md` (640x360 + insets is the strictest size); must report
  0 violations for landscape, portrait and 1024x768/1280x720 before a UI release. Check screenshots visually too.

## Saves
`Game::to_save/from_save` are versioned (`SAVE_VERSION`); persisted structs only gain `#[serde(default)]` fields.
Fixture test: `crates/gloam_core/tests/save_compat.rs` (a v1.0.0 save). Saves keep a `.bak`; unreadable saves are
copied to `expedition.unreadable.json`, never deleted.

## Balance harness
`cargo run -p gloam_core --release --example balance -- --seeds 300` (heuristic bot; automated, provisional — no
human playtesting). Record model usage in `docs/MODEL_USAGE.md`.

## Autonomy
Do not ask for approval on routine creative/technical decisions. Escalate only for authentication,
payments, legal/ownership decisions, hardware, or security-sensitive actions outside the project.

## Definition of done
Playable start-to-finish on Windows and as an installable APK, saves work, tests pass, docs current,
pushed to the private repo, limitations disclosed honestly (never claim untested Android runtime behaviour).
