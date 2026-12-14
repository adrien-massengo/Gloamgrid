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
