//! Save compatibility: a save written by Gloamgrid 1.0.0 must load, play on and round-trip.
//! `tests/fixtures/save_v1.json` was produced by the 1.0.0 rules (a 2-hero crew, mid-dungeon).

use gloam_core::combat::CombatAction;
use gloam_core::game::{Action, Game, Phase, RuleOptions};
use gloam_core::hero::{Archetype, Hero};
use gloam_core::rng::Rng;

const FIXTURE: &str = include_str!("fixtures/save_v1.json");

#[test]
#[ignore = "regenerates the fixture; only valid against the 1.0.0 rules"]
fn generate_v1_fixture() {
    let mut rng = Rng::new(0xFEED);
    let heroes = vec![
        Hero::roll(&mut rng, 1, "Vesk".into(), Archetype::ALL[0]),
        Hero::roll(&mut rng, 2, "Imra".into(), Archetype::ALL[3]),
    ];
    let mut g = Game::new(77, heroes, RuleOptions::default());
    for i in 0..40 {
        let tile = g.dungeon.tile(g.pos).unwrap().clone();
        let d = gloam_core::dungeon::Dir::ALL.into_iter().find(|d| {
            matches!(
                tile.exit(*d),
                gloam_core::dungeon::Exit::Open | gloam_core::dungeon::Exit::Door { locked: false }
            )
        });
        match (&g.phase, d) {
            (Phase::Exploring, Some(d)) => g.apply(Action::Move(d)),
            (Phase::Combat(c), _) if c.result.is_none() => {
                g.apply(Action::Combat(CombatAction::Attack {
                    weapon: 0,
                    target: c.first_living().unwrap_or(0),
                    mighty: false,
                }))
            }
            (Phase::Combat(_), _) => g.apply(Action::Combat(CombatAction::Continue)),
            (Phase::Scene(_), _) => g.apply(Action::Choose(0)),
            _ => g.apply(Action::Continue),
        }
        g.drain_events();
        let _ = i;
    }
    std::fs::write("tests/fixtures/save_v1.json", g.to_save().unwrap()).unwrap();
}

#[test]
fn v1_save_loads_and_keeps_playing() {
    let mut g = Game::from_save(FIXTURE).expect("1.0.0 save must load");
    assert_eq!(g.heroes.len(), 2);
    assert_eq!(g.heroes[0].name, "Vesk");
    let before = g.to_save().unwrap();
    // It must round-trip and accept further actions without panicking.
    let again = Game::from_save(&before).unwrap();
    assert_eq!(again.to_save().unwrap(), before);
    for _ in 0..30 {
        match &g.phase {
            Phase::Combat(c) if c.result.is_none() => g.apply(Action::Combat(CombatAction::Escape)),
            Phase::Combat(_) => g.apply(Action::Combat(CombatAction::Continue)),
            Phase::Scene(_) => g.apply(Action::Choose(0)),
            _ => g.apply(Action::Continue),
        }
        g.drain_events();
    }
}
