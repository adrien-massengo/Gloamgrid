# Model usage record (v1.1.0 cycle)

Policy: lead = Sonnet (medium); scoped implementation = Haiku; complex interconnected work = Sonnet; Opus only for narrow
unresolved problems (none were needed).

| Work | Agent | Model actually used* |
|---|---|---|
| Lead, UI foundation, play/combat/inventory/shop screens, balance tuning, release | lead session | claude-sonnet-5-5 |
| Sprite polish (heroes, contacts, turret, automaton, status icons) | `gloam-assets` | claude-haiku-5-5 |
| Audio polish (sector music, new SFX, loudness tests) | `gloam-assets` | claude-haiku-5-5 |
| Character creation + menus | `gloam-engineering` | claude-sonnet-5-5 |
| Balance harness | `gloam-engineering` | claude-sonnet-5-5 |
| Web research (name screening) | `web-fetch` | claude-haiku-5-5 |

*Read from the `model` field of the subagent transcripts. Reasoning **effort** (medium/low) is not exposed by the
tooling and could not be verified. No Opus escalation occurred.
