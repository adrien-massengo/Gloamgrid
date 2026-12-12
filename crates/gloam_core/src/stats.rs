//! Abilities and ability tests.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ability {
    Brawn,
    Reflex,
    Focus,
    Grit,
}

impl Ability {
    pub const ALL: [Ability; 4] = [
        Ability::Brawn,
        Ability::Reflex,
        Ability::Focus,
        Ability::Grit,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Ability::Brawn => "Brawn",
            Ability::Reflex => "Reflex",
            Ability::Focus => "Focus",
            Ability::Grit => "Grit",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Ability::Brawn => "BRN",
            Ability::Reflex => "REF",
            Ability::Focus => "FOC",
            Ability::Grit => "GRT",
        }
    }
    pub fn usage(self) -> &'static str {
        match self {
            Ability::Brawn => "Melee attacks, forcing doors",
            Ability::Reflex => "Dodging attacks, fleeing, traps",
            Ability::Focus => "Ranged attacks, chips, bargaining",
            Ability::Grit => "Resisting toxins, Static and harm",
        }
    }
}

/// Ability modifiers. Generated in −3..=+3; progression caps them at +6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Abilities {
    pub brawn: i8,
    pub reflex: i8,
    pub focus: i8,
    pub grit: i8,
}

pub const ABILITY_MIN: i8 = -3;
pub const ABILITY_MAX: i8 = 6;

impl Abilities {
    pub fn get(&self, a: Ability) -> i8 {
        match a {
            Ability::Brawn => self.brawn,
            Ability::Reflex => self.reflex,
            Ability::Focus => self.focus,
            Ability::Grit => self.grit,
        }
    }
    pub fn get_mut(&mut self, a: Ability) -> &mut i8 {
        match a {
            Ability::Brawn => &mut self.brawn,
            Ability::Reflex => &mut self.reflex,
            Ability::Focus => &mut self.focus,
            Ability::Grit => &mut self.grit,
        }
    }
    pub fn adjust(&mut self, a: Ability, delta: i8) {
        let v = self.get_mut(a);
        *v = (*v + delta).clamp(ABILITY_MIN, ABILITY_MAX);
    }

    /// Rulebook: roll 2d4 per ability, subtract the first die from the second.
    pub fn roll(rng: &mut Rng) -> Self {
        let mut roll = || (rng.die(4) as i8 - rng.die(4) as i8).clamp(-3, 3);
        Abilities {
            brawn: roll(),
            reflex: roll(),
            focus: roll(),
            grit: roll(),
        }
    }
}

/// The result of a d20 + modifier test against a Difficulty Rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestResult {
    pub ability: Option<Ability>,
    pub natural: u32,
    pub modifier: i32,
    pub dr: i32,
    pub success: bool,
    pub lucky_reroll: bool,
}

impl TestResult {
    pub fn total(&self) -> i32 {
        self.natural as i32 + self.modifier
    }
    pub fn critical(&self) -> bool {
        self.natural == 20
    }
    pub fn fumble(&self) -> bool {
        self.natural == 1
    }
    pub fn describe(&self) -> String {
        let name = self.ability.map(|a| a.short()).unwrap_or("d20");
        let m = if self.modifier >= 0 {
            format!("+{}", self.modifier)
        } else {
            self.modifier.to_string()
        };
        format!(
            "{name} d20 {}{m} = {} vs DR{} — {}{}",
            self.natural,
            self.total(),
            self.dr,
            if self.success { "success" } else { "fail" },
            if self.lucky_reroll {
                " (Luck reroll)"
            } else {
                ""
            }
        )
    }
}

/// Default Difficulty Rating from the rulebook.
pub const DEFAULT_DR: i32 = 12;

/// Rolls d20 + modifier; equal-or-higher succeeds. A natural 20 always succeeds, a natural 1 always fails.
pub fn roll_test(rng: &mut Rng, ability: Option<Ability>, modifier: i32, dr: i32) -> TestResult {
    let natural = rng.die(20);
    let total = natural as i32 + modifier;
    let success = natural == 20 || (natural != 1 && total >= dr);
    TestResult {
        ability,
        natural,
        modifier,
        dr,
        success,
        lucky_reroll: false,
    }
}
