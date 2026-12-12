//! Whole-game soak test: a random bot plays many seeded games through every phase.
//! Catches panics, stalls (no valid progress), and save/load divergence.

use gloam_core::combat::{CombatAction, Turn};
use gloam_core::dungeon::{Dir, Exit};
use gloam_core::game::{Action, Game, Phase, RuleOptions, UnlockMethod};
use gloam_core::hero::Hero;
use gloam_core::rng::Rng;

fn new_game(seed: u64, party: usize) -> Game {
    let mut rng = Rng::new(seed ^ 0xABCD);
    let heroes = (0..party)
        .map(|i| {
            Hero::roll(
                &mut rng,
                i as u32 + 1,
                format!("Hero{i}"),
                gloam_core::hero::Archetype::ALL[(i + seed as usize) % 6],
            )
        })
        .collect();
    let rules = RuleOptions {
        exploding_dice: seed.is_multiple_of(3),
        fixed_armor: seed.is_multiple_of(2),
        ..Default::default()
    };
    Game::new(seed, heroes, rules)
}

/// Pick a plausible action for the current phase.
fn bot_action(g: &Game, rng: &mut Rng) -> Option<Action> {
    Some(match &g.phase {
        Phase::Exploring => {
            if g.dungeon.boss_defeated && rng.chance(1, 3) {
                return Some(Action::Descend);
            }
            let tile = g.dungeon.tile(g.pos)?;
            let mut opts = vec![];
            for d in Dir::ALL {
                match tile.exit(d) {
                    Exit::Open => opts.push(Action::Move(d)),
                    Exit::Door { locked: false } => {
                        opts.push(Action::Move(d));
                        opts.push(Action::Move(d));
                    }
                    Exit::Door { locked: true } => {
                        opts.push(Action::Unlock(d, UnlockMethod::Force))
                    }
                    Exit::Wall => {}
                }
            }
            if g.interaction_here().is_some() && rng.chance(1, 3) {
                return Some(Action::Interact);
            }
            if g.floor.get(&g.pos).is_some_and(|f| !f.is_empty()) && rng.chance(1, 3) {
                return Some(Action::Search);
            }
            if !g.heroes[g.leader_index()].pack.is_empty() && rng.chance(1, 10) {
                return Some(Action::UseItem {
                    hero: g.leader_index(),
                    item: 0,
                });
            }
            rng.pick(&opts)?.clone()
        }
        Phase::Scene(_) => {
            let choices: Vec<u16> = g
                .scene_choices()
                .into_iter()
                .filter(|c| c.enabled)
                .map(|c| c.code)
                .collect();
            if rng.chance(1, 4) {
                Action::Choose(0)
            } else {
                Action::Choose(*rng.pick(&choices)?)
            }
        }
        Phase::Combat(c) => {
            if c.result.is_some() {
                return Some(Action::Combat(CombatAction::Continue));
            }
            let Turn::Hero(h) = c.turn else {
                return Some(Action::Combat(CombatAction::Continue));
            };
            let hero = &g.heroes[h];
            let target = rng.index(c.enemies.len());
            match rng.die(10) {
                1 if !hero.chips.is_empty() => {
                    Action::Combat(CombatAction::Cast { chip: 0, target })
                }
                2 => Action::Combat(CombatAction::Escape),
                3 if !hero.pack.is_empty() => Action::Combat(CombatAction::UseItem { item: 0 }),
                4 => Action::Combat(CombatAction::ToggleLuck),
                _ => Action::Combat(CombatAction::Attack {
                    weapon: 0,
                    target,
                    mighty: rng.chance(1, 5),
                }),
            }
        }
        Phase::Shop(_) => {
            if rng.chance(1, 3) {
                Action::Buy {
                    index: rng.index(36),
                    hero: g.leader_index(),
                }
            } else {
                Action::Continue
            }
        }
        Phase::LevelUp(_) | Phase::Victory => Action::Continue,
        Phase::GameOver | Phase::Ended(_) => return None,
    })
}

#[test]
fn bots_play_many_games_without_panics_or_stalls() {
    let mut finished = 0;
    let mut bosses = 0;
    for seed in 0..150u64 {
        let mut g = new_game(seed, 1 + (seed % 3) as usize);
        let mut rng = Rng::new(seed);
        let mut idle = 0;
        for step in 0..3000 {
            let Some(a) = bot_action(&g, &mut rng) else {
                break;
            };
            let before = g.to_save().unwrap();
            g.apply(a.clone());
            g.drain_events();
            if g.to_save().unwrap() == before {
                idle += 1;
                assert!(
                    idle < 200,
                    "seed {seed}: stalled at step {step} in {:?} after {a:?}",
                    std::mem::discriminant(&g.phase)
                );
            } else {
                idle = 0;
            }
            for h in &g.heroes {
                assert!(h.hp <= h.max_hp, "seed {seed}: hp above max");
                assert!(!h.alive || h.hp > 0, "seed {seed}: living hero at 0 hp");
            }
            if step % 97 == 0 {
                let restored = Game::from_save(&g.to_save().unwrap()).unwrap();
                assert_eq!(restored.to_save().unwrap(), g.to_save().unwrap());
            }
        }
        if g.is_over() {
            finished += 1;
        }
        bosses += g.stats.bosses.len();
    }
    // Sanity: random play should sometimes die and sometimes kill bosses.
    assert!(finished > 0);
    assert!(bosses > 0, "no boss was ever defeated");
}
