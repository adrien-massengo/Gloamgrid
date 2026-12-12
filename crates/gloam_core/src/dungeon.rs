//! Procedural tile dungeon.
//!
//! Like the tabletop game, tiles are generated only when a door is opened, preserving the
//! uncertainty of what lies beyond. Placement follows the physical rules — the new tile is
//! rotated so its passage meets the door, and any exit that runs into an existing wall is
//! blocked — with digital safeguards: the dungeon always keeps at least one reachable
//! unexplored door until the boss has been found, so a layout can never soft-lock.

use crate::encounter::Encounter;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub const fn new(x: i32, y: i32) -> Self {
        Pos { x, y }
    }
    pub fn step(self, d: Dir) -> Pos {
        let (dx, dy) = d.delta();
        Pos::new(self.x + dx, self.y + dy)
    }
    pub fn key(self) -> String {
        format!("{},{}", self.x, self.y)
    }
}

// Serialised as "x,y" so positions can key JSON maps.
impl Serialize for Pos {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.key())
    }
}

impl<'de> Deserialize<'de> for Pos {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        let (x, y) = s
            .split_once(',')
            .ok_or_else(|| serde::de::Error::custom("bad position"))?;
        let parse = |v: &str| v.trim().parse::<i32>().map_err(serde::de::Error::custom);
        Ok(Pos::new(parse(x)?, parse(y)?))
    }
}

/// North is "up" on screen (negative y).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dir {
    N,
    E,
    S,
    W,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::N, Dir::E, Dir::S, Dir::W];
    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::N => (0, -1),
            Dir::E => (1, 0),
            Dir::S => (0, 1),
            Dir::W => (-1, 0),
        }
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::N => Dir::S,
            Dir::E => Dir::W,
            Dir::S => Dir::N,
            Dir::W => Dir::E,
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Dir::N => "north",
            Dir::E => "east",
            Dir::S => "south",
            Dir::W => "west",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileKind {
    Entrance,
    Room,
    Corridor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Exit {
    Wall,
    /// An open passage to an explored neighbour.
    Open,
    /// A closed door leading to unexplored space.
    Door {
        locked: bool,
    },
}

impl Exit {
    pub fn is_passable_side(self) -> bool {
        !matches!(self, Exit::Wall)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub kind: TileKind,
    pub exits: [Exit; 4],
    pub encounter: Encounter,
    /// Visual variant for the renderer (room shape / decoration seed).
    pub variant: u32,
    /// Encounter was revealed by peeking but the tile hasn't been entered yet.
    pub peeked: bool,
    pub visited: bool,
    /// Chip of Light ward placed on this tile.
    pub warded: bool,
}

impl Tile {
    pub fn exit(&self, d: Dir) -> Exit {
        self.exits[d.index()]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dungeon {
    pub depth: u32,
    pub tiles: BTreeMap<Pos, Tile>,
    pub boss_found: bool,
    pub boss_defeated: bool,
    /// Tiles that have been generated (entered or peeked) — drives boss pacing.
    pub tiles_generated: u32,
}

pub const ENTRANCE: Pos = Pos::new(0, 0);
/// Chance (in 4) that a new door is locked; the print-and-play deck has ~1/4 locked doors.
const LOCKED_IN_4: u32 = 1;

impl Dungeon {
    pub fn new(depth: u32, rng: &mut Rng) -> Self {
        let mut d = Dungeon {
            depth,
            tiles: BTreeMap::new(),
            boss_found: false,
            boss_defeated: false,
            tiles_generated: 0,
        };
        // Entrance: a crossroads; the south side is the stairway back to the surface.
        let mut exits = [Exit::Wall; 4];
        for dir in [Dir::N, Dir::E, Dir::W] {
            exits[dir.index()] = Exit::Door {
                locked: rng.chance(LOCKED_IN_4, 4),
            };
        }
        // Never start with every door locked.
        if exits
            .iter()
            .all(|e| matches!(e, Exit::Door { locked: true } | Exit::Wall))
        {
            exits[Dir::N.index()] = Exit::Door { locked: false };
        }
        d.tiles.insert(
            ENTRANCE,
            Tile {
                kind: TileKind::Entrance,
                exits,
                encounter: Encounter::Cleared,
                variant: 0,
                peeked: false,
                visited: true,
                warded: false,
            },
        );
        d
    }

    pub fn tile(&self, p: Pos) -> Option<&Tile> {
        self.tiles.get(&p)
    }
    pub fn tile_mut(&mut self, p: Pos) -> Option<&mut Tile> {
        self.tiles.get_mut(&p)
    }

    /// Generate the tile behind a door at `from` facing `dir`. Returns the new position.
    /// The door is turned into an open passage.
    pub fn generate_beyond(
        &mut self,
        from: Pos,
        dir: Dir,
        encounter: Encounter,
        rng: &mut Rng,
    ) -> Pos {
        let at = from.step(dir);
        if self.tiles.contains_key(&at) {
            return at;
        }
        let entry = dir.opposite();
        // Rulebook "without tiles": d4 1–2 corridor, 3–4 room; another d4 for the number of exits.
        let kind = if rng.die(4) <= 2 {
            TileKind::Corridor
        } else {
            TileKind::Room
        };
        let n_exits = rng.die(4) as usize;
        let mut others: Vec<Dir> = Dir::ALL.iter().copied().filter(|d| *d != entry).collect();
        // Shuffle (Fisher–Yates).
        for i in (1..others.len()).rev() {
            let j = rng.index(i + 1);
            others.swap(i, j);
        }
        let mut exits = [Exit::Wall; 4];
        exits[entry.index()] = Exit::Open;
        for d in others.iter().take(n_exits.saturating_sub(1)) {
            exits[d.index()] = self.exit_towards(at, *d, rng);
        }
        let tile = Tile {
            kind,
            exits,
            encounter,
            variant: rng.next_u32(),
            peeked: false,
            visited: false,
            warded: false,
        };
        self.tiles.insert(at, tile);
        self.tiles_generated += 1;
        // Open the door we came through and reconcile neighbours of the new tile.
        if let Some(t) = self.tiles.get_mut(&from) {
            t.exits[dir.index()] = Exit::Open;
        }
        self.reconcile(at);
        if !self.boss_found {
            self.ensure_frontier(at, rng);
        }
        at
    }

    fn exit_towards(&self, at: Pos, d: Dir, rng: &mut Rng) -> Exit {
        match self.tiles.get(&at.step(d)) {
            Some(n) if n.exit(d.opposite()).is_passable_side() => Exit::Open,
            Some(_) => Exit::Wall,
            None => Exit::Door {
                locked: rng.chance(LOCKED_IN_4, 4),
            },
        }
    }

    /// Make the edges between `at` and its neighbours consistent: a door/passage on one side
    /// facing a wall on the other is blocked; facing a passage it becomes an open connection.
    fn reconcile(&mut self, at: Pos) {
        for d in Dir::ALL {
            let np = at.step(d);
            let Some(n_exit) = self.tiles.get(&np).map(|n| n.exit(d.opposite())) else {
                continue;
            };
            let my_exit = self.tiles[&at].exit(d);
            let connected = my_exit.is_passable_side() && n_exit.is_passable_side();
            let (mine, theirs) = if connected {
                (Exit::Open, Exit::Open)
            } else {
                (Exit::Wall, Exit::Wall)
            };
            if let Some(t) = self.tiles.get_mut(&at) {
                t.exits[d.index()] = mine;
            }
            if let Some(t) = self.tiles.get_mut(&np) {
                t.exits[d.opposite().index()] = theirs;
            }
        }
    }

    /// All closed doors leading to unexplored space: `(tile, dir)`.
    pub fn frontier(&self) -> Vec<(Pos, Dir)> {
        let mut out = vec![];
        for (p, t) in &self.tiles {
            for d in Dir::ALL {
                if matches!(t.exit(d), Exit::Door { .. }) && !self.tiles.contains_key(&p.step(d)) {
                    out.push((*p, d));
                }
            }
        }
        out
    }

    /// Guarantee at least one closed door remains somewhere reachable. Prefers adding one to the
    /// newest tile; falls back to any explored tile with free space beside it.
    fn ensure_frontier(&mut self, newest: Pos, rng: &mut Rng) {
        if !self.frontier().is_empty() {
            return;
        }
        let mut candidates: Vec<Pos> = vec![newest];
        candidates.extend(self.tiles.keys().copied().filter(|p| *p != newest));
        for p in candidates {
            let free: Vec<Dir> = Dir::ALL
                .iter()
                .copied()
                .filter(|d| {
                    !self.tiles.contains_key(&p.step(*d)) && !(p == ENTRANCE && *d == Dir::S)
                })
                .collect();
            if let Some(d) = rng.pick(&free).copied() {
                if let Some(t) = self.tiles.get_mut(&p) {
                    t.exits[d.index()] = Exit::Door { locked: false };
                }
                return;
            }
        }
    }

    /// Break through a wall (breach charge): creates a door if the far side is unexplored,
    /// or an open passage if it is explored. Returns false if impossible.
    pub fn break_wall(&mut self, at: Pos, d: Dir) -> bool {
        if at == ENTRANCE && d == Dir::S {
            return false;
        }
        let Some(t) = self.tiles.get(&at) else {
            return false;
        };
        if t.exit(d) != Exit::Wall {
            return false;
        }
        let np = at.step(d);
        let explored = self.tiles.contains_key(&np);
        if let Some(t) = self.tiles.get_mut(&at) {
            t.exits[d.index()] = if explored {
                Exit::Open
            } else {
                Exit::Door { locked: false }
            };
        }
        if explored && let Some(n) = self.tiles.get_mut(&np) {
            n.exits[d.opposite().index()] = Exit::Open;
        }
        true
    }

    /// Positions reachable from `from` through open passages (doors excluded).
    pub fn reachable(&self, from: Pos) -> Vec<Pos> {
        let mut seen = vec![from];
        let mut stack = vec![from];
        while let Some(p) = stack.pop() {
            let Some(t) = self.tiles.get(&p) else {
                continue;
            };
            for d in Dir::ALL {
                let np = p.step(d);
                if t.exit(d) == Exit::Open && self.tiles.contains_key(&np) && !seen.contains(&np) {
                    seen.push(np);
                    stack.push(np);
                }
            }
        }
        seen
    }

    pub fn unlock(&mut self, at: Pos, d: Dir) {
        if let Some(t) = self.tiles.get_mut(&at)
            && let Exit::Door { .. } = t.exit(d)
        {
            t.exits[d.index()] = Exit::Door { locked: false };
        }
    }

    pub fn bounds(&self) -> (Pos, Pos) {
        let xs = self.tiles.keys().map(|p| p.x);
        let ys = self.tiles.keys().map(|p| p.y);
        let (minx, maxx) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
        let (miny, maxy) = (ys.clone().min().unwrap_or(0), ys.max().unwrap_or(0));
        (Pos::new(minx, miny), Pos::new(maxx, maxy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Explore greedily through random doors; the dungeon must never run out of doors before
    /// the boss is found, and all tiles must stay mutually reachable.
    #[test]
    fn exploration_never_softlocks_and_stays_connected() {
        for seed in 0..200u64 {
            let mut rng = Rng::new(seed);
            let mut d = Dungeon::new(1, &mut rng);
            for _ in 0..60 {
                let f = d.frontier();
                assert!(
                    !f.is_empty(),
                    "seed {seed}: no frontier with {} tiles",
                    d.tiles.len()
                );
                let (p, dir) = f[rng.index(f.len())];
                d.generate_beyond(p, dir, Encounter::Cleared, &mut rng);
            }
            let reach = d.reachable(ENTRANCE);
            assert_eq!(
                reach.len(),
                d.tiles.len(),
                "seed {seed}: disconnected tiles"
            );
            // Edge consistency: an Open exit always faces an Open exit.
            for (p, t) in &d.tiles {
                for dir in Dir::ALL {
                    if t.exit(dir) == Exit::Open {
                        let n = d.tile(p.step(dir)).expect("open exit to nowhere");
                        assert_eq!(n.exit(dir.opposite()), Exit::Open, "seed {seed}");
                    }
                }
            }
        }
    }

    #[test]
    fn breach_charge_breaks_walls() {
        let mut rng = Rng::new(3);
        let mut d = Dungeon::new(1, &mut rng);
        assert!(!d.break_wall(ENTRANCE, Dir::S));
        let p = d.generate_beyond(ENTRANCE, Dir::N, Encounter::Cleared, &mut rng);
        let wall = Dir::ALL
            .into_iter()
            .find(|x| d.tile(p).unwrap().exit(*x) == Exit::Wall);
        if let Some(w) = wall {
            assert!(d.break_wall(p, w));
            assert_ne!(d.tile(p).unwrap().exit(w), Exit::Wall);
        }
    }
}
