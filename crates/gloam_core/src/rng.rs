//! Seeded, serialisable random number generation and dice.
//!
//! The generator state lives inside the saved game so that a save restores the
//! exact same future rolls, and tests can reproduce any situation from a seed.

use serde::{Deserialize, Serialize};
use std::fmt;

/// PCG32 (XSH-RR). Small, fast, good statistical quality, trivially serialisable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rng {
    state: u64,
    inc: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng {
            state: 0,
            inc: (seed.rotate_left(17) << 1) | 1,
        };
        rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        rng.next_u32();
        rng
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// Uniform integer in `1..=sides` (returns 1 for `sides <= 1`).
    pub fn die(&mut self, sides: u32) -> u32 {
        if sides <= 1 {
            return 1;
        }
        // Lemire-style rejection to avoid modulo bias.
        let threshold = sides.wrapping_neg() % sides;
        loop {
            let r = self.next_u32();
            if r >= threshold {
                return r % sides + 1;
            }
        }
    }

    /// Uniform index in `0..len` (0 when `len == 0`).
    pub fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            (self.die(len as u32) - 1) as usize
        }
    }

    pub fn chance(&mut self, numerator: u32, denominator: u32) -> bool {
        self.die(denominator) <= numerator
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            items.get(self.index(items.len()))
        }
    }
}

/// A dice expression such as `d6`, `2d4` or `d8+1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dice {
    pub count: u8,
    pub sides: u8,
    pub bonus: i8,
}

impl Dice {
    pub const fn d(sides: u8) -> Self {
        Dice {
            count: 1,
            sides,
            bonus: 0,
        }
    }
    pub const fn nd(count: u8, sides: u8) -> Self {
        Dice {
            count,
            sides,
            bonus: 0,
        }
    }
    pub const fn plus(self, bonus: i8) -> Self {
        Dice { bonus, ..self }
    }
    pub fn max(&self) -> i32 {
        self.count as i32 * self.sides as i32 + self.bonus as i32
    }
    /// Average used by the "fixed armor" optional rule (d2=1, d4=2 … half the die).
    pub fn half(&self) -> i32 {
        (self.count as i32 * self.sides as i32) / 2 + self.bonus as i32
    }
    /// One die size larger (d4 → d6 → d8 → d10 → d12 → d20), used by chip backlash.
    pub fn step_up(self) -> Self {
        let sides = match self.sides {
            0..=2 => 4,
            3..=4 => 6,
            5..=6 => 8,
            7..=8 => 10,
            9..=10 => 12,
            _ => 20,
        };
        Dice { sides, ..self }
    }
}

impl fmt::Display for Dice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.count > 1 {
            write!(f, "{}", self.count)?;
        }
        write!(f, "d{}", self.sides)?;
        match self.bonus {
            0 => Ok(()),
            b if b > 0 => write!(f, "+{b}"),
            b => write!(f, "{b}"),
        }
    }
}

/// Outcome of rolling a [`Dice`], keeping the individual faces for the combat log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roll {
    pub dice: Dice,
    pub faces: Vec<u32>,
    pub total: i32,
}

impl Roll {
    pub fn describe(&self) -> String {
        let faces: Vec<String> = self.faces.iter().map(|f| f.to_string()).collect();
        if self.faces.len() == 1 && self.dice.bonus == 0 {
            format!("{} → {}", self.dice, self.total)
        } else {
            format!("{} [{}] → {}", self.dice, faces.join("+"), self.total)
        }
    }
}

impl Rng {
    /// Roll dice. With `exploding`, any die showing its maximum is rolled again and added.
    pub fn roll(&mut self, dice: Dice, exploding: bool) -> Roll {
        let mut faces = Vec::with_capacity(dice.count as usize);
        let mut total = dice.bonus as i32;
        for _ in 0..dice.count {
            // Cap explosion chains so a d2 cannot loop for long; 10 is effectively unbounded.
            let mut chain = 0;
            loop {
                let face = self.die(dice.sides as u32);
                faces.push(face);
                total += face as i32;
                chain += 1;
                if !(exploding && dice.sides > 1 && face == dice.sides as u32 && chain < 10) {
                    break;
                }
            }
        }
        Roll { dice, faces, total }
    }

    pub fn roll_total(&mut self, dice: Dice) -> i32 {
        self.roll(dice, false).total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_in_range() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for sides in [2u32, 3, 4, 6, 8, 10, 12, 20] {
            for _ in 0..500 {
                let x = a.die(sides);
                assert_eq!(x, b.die(sides));
                assert!((1..=sides).contains(&x));
            }
        }
    }

    #[test]
    fn all_faces_appear() {
        let mut r = Rng::new(7);
        let mut seen = [false; 6];
        for _ in 0..200 {
            seen[r.die(6) as usize - 1] = true;
        }
        assert!(seen.iter().all(|s| *s));
    }

    #[test]
    fn exploding_dice_can_exceed_max() {
        let mut r = Rng::new(1);
        let max_seen = (0..2000)
            .map(|_| r.roll(Dice::d(4), true).total)
            .max()
            .unwrap();
        assert!(max_seen > 4);
        let mut r = Rng::new(1);
        assert!((0..2000).all(|_| r.roll(Dice::d(4), false).total <= 4));
    }

    #[test]
    fn dice_display_and_step() {
        assert_eq!(Dice::nd(2, 4).to_string(), "2d4");
        assert_eq!(Dice::d(8).plus(1).to_string(), "d8+1");
        assert_eq!(Dice::d(4).step_up(), Dice::d(6));
        assert_eq!(Dice::d(10).step_up(), Dice::d(12));
        assert_eq!(Dice::d(6).half(), 3);
    }
}
