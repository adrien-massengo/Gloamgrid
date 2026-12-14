//! Touch/mouse gesture handling shared by all screens.
//!
//! * [`DragGuard`] separates taps from drags, so scrolling or panning never activates the
//!   button under the finger (and multi-touch pinches never click through).
//! * [`MapCam`] holds the exploration map's pan/zoom; dragging pans, pinch or wheel zooms, and
//!   it never commits a game action.
//! * Tap-to-move: [`find_route`] plans a path over explored passages; the `route_step` system
//!   walks it one step at a time and stops when anything interrupts.

use crate::layout::Layout;
use crate::ui::{Pending, Session, Ui, UiAct};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::Touches;
use bevy::picking::events::{PointerDrag, PointerPress};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use gloam_core::Game;
use gloam_core::dungeon::{Dir, Exit, Pos};
use gloam_core::game::{Action, Phase};
use std::collections::{BTreeMap, VecDeque};

/// Pointer travel (logical px) above which a press counts as a drag, not a tap.
pub const TAP_SLOP: f32 = 9.0;

#[derive(Resource, Default)]
pub struct DragGuard {
    /// Largest drag distance since the last press.
    pub moved: f32,
    /// Taps are ignored until this elapsed-time (seconds), e.g. right after a pinch.
    pub block_until: f32,
}

impl DragGuard {
    /// True if the activation should be swallowed. Resets the drag state.
    pub fn swallow(&mut self, now: f32) -> bool {
        let bad = self.moved > TAP_SLOP || now < self.block_until;
        self.moved = 0.0;
        bad
    }
}

/// Exploration map camera (canvas units); `pan` is an offset from the party, `zoom` multiplies
/// the base tile size.
#[derive(Resource)]
pub struct MapCam {
    pub pan: Vec2,
    pub zoom: f32,
    /// Where the party was when the camera last followed it.
    pub followed: Option<(u32, Pos)>,
    pinch_prev: Option<f32>,
}

impl Default for MapCam {
    fn default() -> Self {
        MapCam {
            pan: Vec2::ZERO,
            zoom: 1.0,
            followed: None,
            pinch_prev: None,
        }
    }
}

impl MapCam {
    pub const MIN_ZOOM: f32 = 0.45;
    pub const MAX_ZOOM: f32 = 1.8;

    pub fn recenter(&mut self) {
        self.pan = Vec2::ZERO;
    }

    pub fn zoom_by(&mut self, k: f32) {
        self.zoom = (self.zoom * k).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
    }

    /// Automatic camera tracking: recentre whenever the party enters a new tile or depth.
    pub fn follow(&mut self, depth: u32, pos: Pos) {
        if self.followed != Some((depth, pos)) {
            self.followed = Some((depth, pos));
            self.recenter();
        }
    }
}

/// The map viewport (pan/zoom/hover target).
#[derive(Component)]
pub struct MapArea;

/// The anchor node whose transform is driven by [`MapCam`].
#[derive(Component)]
pub struct MapLayer;

pub fn on_press(_ev: On<PointerPress>, mut guard: ResMut<DragGuard>) {
    guard.moved = 0.0;
}

pub fn on_drag(
    mut ev: On<PointerDrag>,
    mut areas: Query<&mut ScrollPosition, With<ScrollArea>>,
    maps: Query<(), With<MapArea>>,
    mut cam: ResMut<MapCam>,
    mut guard: ResMut<DragGuard>,
    scale: Res<UiScale>,
    touches: Res<Touches>,
) {
    guard.moved = guard.moved.max(ev.distance.length());
    let k = 1.0 / scale.0.max(0.1);
    // The event bubbles up the hierarchy; the first scroll area / map it reaches consumes it.
    if let Ok(mut sp) = areas.get_mut(ev.entity) {
        sp.y = (sp.y - ev.delta.y * k).max(0.0);
        ev.propagate(false);
    } else if maps.contains(ev.entity) {
        if touches.iter().count() < 2 {
            cam.pan += ev.delta * k;
        }
        ev.propagate(false);
    }
}

/// Pinch-to-zoom (touch) and wheel zoom (desktop, while hovering the map).
pub fn zoom_input(
    time: Res<Time>,
    touches: Res<Touches>,
    mut wheel: MessageReader<MouseWheel>,
    maps: Query<&Hovered, With<MapArea>>,
    mut cam: ResMut<MapCam>,
    mut guard: ResMut<DragGuard>,
) {
    let Ok(hover) = maps.single() else {
        cam.pinch_prev = None;
        wheel.clear();
        return;
    };
    let pts: Vec<Vec2> = touches.iter().map(|t| t.position()).collect();
    if pts.len() >= 2 {
        let d = pts[0].distance(pts[1]);
        if let Some(prev) = cam.pinch_prev
            && prev > 1.0
        {
            cam.zoom_by((d / prev).clamp(0.9, 1.1));
        }
        cam.pinch_prev = Some(d);
        // Keep taps blocked while two fingers are down and briefly afterwards.
        guard.block_until = time.elapsed_secs() + 0.35;
    } else {
        cam.pinch_prev = None;
    }
    for w in wheel.read() {
        if hover.get() {
            let steps = match w.unit {
                MouseScrollUnit::Line => w.y,
                MouseScrollUnit::Pixel => w.y / 40.0,
            };
            cam.zoom_by(1.12f32.powf(steps));
        }
    }
}

/// Applies the camera to the map layer without rebuilding the screen.
pub fn apply_map_cam(cam: Res<MapCam>, mut layers: Query<&mut UiTransform, With<MapLayer>>) {
    for mut t in &mut layers {
        t.translation = Val2::px(cam.pan.x, cam.pan.y);
        t.scale = Vec2::splat(cam.zoom);
    }
}

/// Shortest path over explored passages (`Exit::Open`) from `from` to `to`.
pub fn find_route(
    tiles: &BTreeMap<Pos, gloam_core::dungeon::Tile>,
    from: Pos,
    to: Pos,
) -> Option<Vec<Dir>> {
    if from == to {
        return Some(vec![]);
    }
    let mut prev: BTreeMap<Pos, (Pos, Dir)> = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(p) = queue.pop_front() {
        let Some(tile) = tiles.get(&p) else { continue };
        for d in Dir::ALL {
            if tile.exit(d) != Exit::Open {
                continue;
            }
            let n = p.step(d);
            if n == from || prev.contains_key(&n) || !tiles.contains_key(&n) {
                continue;
            }
            prev.insert(n, (p, d));
            if n == to {
                let mut path = vec![d];
                let mut cur = p;
                while cur != from {
                    let (pp, dd) = prev[&cur];
                    path.push(dd);
                    cur = pp;
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(n);
        }
    }
    None
}

/// Plan a walk to `to`: adjacent doors/passages are a single step, farther tiles use a route.
pub fn plan_walk(g: &Game, to: Pos) -> Vec<Dir> {
    if let Some(tile) = g.dungeon.tile(g.pos) {
        for d in Dir::ALL {
            if g.pos.step(d) == to
                && !matches!(tile.exit(d), Exit::Wall | Exit::Door { locked: true })
            {
                return vec![d];
            }
        }
    }
    find_route(&g.dungeon.tiles, g.pos, to).unwrap_or_default()
}

/// Walks a planned route one step per tick; any interruption (combat, scene, ...) cancels it.
pub fn route_step(
    time: Res<Time>,
    session: Res<Session>,
    mut ui: ResMut<Ui>,
    mut pending: ResMut<Pending>,
    mut cooldown: Local<f32>,
    layout: Res<Layout>,
) {
    let _ = &layout;
    if ui.route.is_empty() {
        return;
    }
    let Some(g) = session.game.as_ref() else {
        ui.route.clear();
        return;
    };
    if !matches!(g.phase, Phase::Exploring) || ui.modal != crate::ui::Modal::None {
        ui.route.clear();
        return;
    }
    *cooldown -= time.delta_secs();
    if *cooldown > 0.0 || !pending.0.is_empty() {
        return;
    }
    if let Some(d) = ui.route.pop_front() {
        pending.0.push(UiAct::Game(Action::Move(d)));
        *cooldown = 0.14;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gloam_core::dungeon::{Tile, TileKind};
    use gloam_core::encounter::Encounter;

    fn tile(exits: [Exit; 4]) -> Tile {
        Tile {
            kind: TileKind::Room,
            exits,
            encounter: Encounter::Empty,
            variant: 0,
            peeked: false,
            visited: true,
            warded: false,
        }
    }

    #[test]
    fn routes_along_open_passages() {
        use Exit::{Open, Wall};
        // (0,0) - (1,0) - (2,0) in a line; exits are N,E,S,W.
        let mut t = BTreeMap::new();
        t.insert(Pos::new(0, 0), tile([Wall, Open, Wall, Wall]));
        t.insert(Pos::new(1, 0), tile([Wall, Open, Wall, Open]));
        t.insert(Pos::new(2, 0), tile([Wall, Wall, Wall, Open]));
        assert_eq!(
            find_route(&t, Pos::new(0, 0), Pos::new(2, 0)),
            Some(vec![Dir::E, Dir::E])
        );
        assert_eq!(
            find_route(&t, Pos::new(2, 0), Pos::new(0, 0)),
            Some(vec![Dir::W, Dir::W])
        );
        // Unconnected target.
        assert_eq!(find_route(&t, Pos::new(0, 0), Pos::new(5, 5)), None);
    }

    #[test]
    fn drag_guard_swallows_drags_not_taps() {
        let mut g = DragGuard::default();
        g.moved = 3.0;
        assert!(!g.swallow(1.0));
        g.moved = 30.0;
        assert!(g.swallow(1.0));
        assert!(!g.swallow(1.0), "state resets after a swallowed activation");
        g.block_until = 2.0;
        assert!(g.swallow(1.5));
    }
}
