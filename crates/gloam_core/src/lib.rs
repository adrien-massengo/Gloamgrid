//! Gloamgrid — engine-independent rules, content and game state.
//!
//! Nothing in this crate depends on Bevy: front-ends read [`game::Game`] and submit
//! [`game::Action`]s. All randomness flows through the seeded [`rng::Rng`] stored in the game,
//! so a save file reproduces its future exactly and tests are deterministic.

pub mod bestiary;
pub mod combat;
pub mod contacts;
pub mod dungeon;
pub mod encounter;
pub mod explore;
pub mod game;
pub mod hero;
pub mod items;
pub mod rng;
pub mod scenario;
pub mod sites;
pub mod stats;
pub mod treasure;

pub use game::{Action, Game, Phase};
