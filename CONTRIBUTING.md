# Contributing to Gloamgrid

Thanks for your interest! Gloamgrid is a small, original game; contributions that keep it original and
polished are welcome.

## Ground rules
- **Original work only.** Do not submit names, text, art, audio, mechanics-text or structure taken from other
  games, tabletop systems or franchises, and no generative-AI imagery or paid/third-party assets. Procedural
  art and synthesized audio must be produced by the code in `crates/gloam_assets`.
- **Licence of contributions.** Code you contribute is licensed `MIT OR Apache-2.0`; creative content (art,
  audio, narrative) is licensed `CC BY 4.0`, as described in [docs/LICENSING.md](docs/LICENSING.md). By opening a
  pull request you confirm you have the right to contribute under those terms. Note any AI assistance in the PR.
- Keep the architecture boundaries: rules in `gloam_core` (no Bevy), assets in `gloam_assets`, presentation in
  `gloam_game`. All randomness uses the seeded `Rng` stored in `Game`.

## Workflow
```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
```
New rules or content need tests (scenario validator, simulation). UI changes: check portrait phone (360×640 …
412×915), landscape and desktop layouts, and that every action is reachable by touch alone. Save-format changes
need a version bump, a migration and a fixture test (see `crates/gloam_core/tests/save_compat.rs`).

## Reporting bugs
Open an issue with platform, version, steps and (if possible) the save file. Security problems: see
[SECURITY.md](SECURITY.md).
