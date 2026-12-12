//! Encounters placed in tiles, and the persistent state they keep.

use crate::combat::Enemy;
use crate::items::Item;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Empty,
    Site,
    Treasure,
    Contact,
    Monster,
    Boss,
}

impl Category {
    /// d20: 1–3 empty, 4–6 site, 7–9 treasure, 10–12 contact, 13–17 monster, 18–20 boss.
    pub fn from_d20(r: u32) -> Self {
        match r {
            1..=3 => Category::Empty,
            4..=6 => Category::Site,
            7..=9 => Category::Treasure,
            10..=12 => Category::Contact,
            13..=17 => Category::Monster,
            _ => Category::Boss,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Category::Empty => "Empty",
            Category::Site => "Site",
            Category::Treasure => "Treasure",
            Category::Contact => "Contact",
            Category::Monster => "Monsters",
            Category::Boss => "BOSS",
        }
    }
}

/// Persistent state of a site or contact tile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SiteState {
    /// The first-entry text and effects have fired.
    pub entered: bool,
    /// The site is used up (no more options).
    pub resolved: bool,
    /// The contact has left, died or been recruited.
    pub gone: bool,
    /// Multi-step progress for quests and puzzles.
    pub stage: u8,
    /// Bitmask of once-per-tile options already taken.
    pub used: u32,
    /// Shop stock (valid when `stocked`).
    pub stock: Vec<Item>,
    pub stocked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Encounter {
    /// Nothing (yet) — entrance, or an encounter fully dealt with.
    Cleared,
    Empty,
    Site {
        id: u8,
        state: SiteState,
    },
    Treasure {
        item: Option<Item>,
        scrip: u32,
    },
    Contact {
        id: u8,
        state: SiteState,
    },
    /// Monsters waiting in the tile. They persist (with wounds) if you flee.
    Monsters {
        id: u8,
        enemies: Vec<Enemy>,
    },
    Boss {
        id: u8,
        enemies: Vec<Enemy>,
    },
}

impl Encounter {
    pub fn category(&self) -> Option<Category> {
        Some(match self {
            Encounter::Cleared => return None,
            Encounter::Empty => Category::Empty,
            Encounter::Site { .. } => Category::Site,
            Encounter::Treasure { .. } => Category::Treasure,
            Encounter::Contact { .. } => Category::Contact,
            Encounter::Monsters { .. } => Category::Monster,
            Encounter::Boss { .. } => Category::Boss,
        })
    }
    pub fn is_hostile(&self) -> bool {
        matches!(self, Encounter::Monsters { .. } | Encounter::Boss { .. })
    }
}

/// Boss pacing (digital adaptation A-03): no boss before this many tiles have been revealed,
/// and after `BOSS_PITY_AFTER` tiles the boss range widens so every delve reaches a climax.
pub const BOSS_EARLIEST: u32 = 6;
pub const BOSS_PITY_AFTER: u32 = 18;

/// Roll an encounter category for a newly revealed tile.
pub fn roll_category(
    rng: &mut Rng,
    corridor: bool,
    tiles_generated: u32,
    boss_available: bool,
) -> Category {
    loop {
        let r = rng.die(20);
        let mut cat = Category::from_d20(r);
        if boss_available && tiles_generated >= BOSS_PITY_AFTER && r >= 14 && !corridor {
            cat = Category::Boss;
        }
        if cat == Category::Boss && (corridor || !boss_available || tiles_generated < BOSS_EARLIEST)
        {
            // Corridors reroll bosses (rulebook); early/after-victory bosses reroll too.
            continue;
        }
        return cat;
    }
}
