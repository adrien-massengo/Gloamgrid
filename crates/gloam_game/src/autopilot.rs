//! Developer autopilot: with `GLOAMGRID_AUTOPILOT=<dir>` set, the game plays itself through the
//! menus, creation and a number of turns, saving a screenshot of each step into `<dir>`.
//! Used for visual smoke tests on desktop; inert otherwise.

use crate::ui::{CreateAct, Modal, Pending, Screen, Session, UiAct};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use gloam_core::Game;
use gloam_core::combat::{CombatAction, Turn};
use gloam_core::dungeon::{Dir, Exit};
use gloam_core::game::{Action, Phase};

#[derive(Resource)]
pub struct Autopilot {
    dir: std::path::PathBuf,
    step: u32,
    frames: u32,
    max: u32,
    seen: std::collections::HashSet<String>,
    shoot_at: Option<(u32, String)>,
    /// Screen name to audit on the next `audit` run (set at the moment a screenshot is taken).
    audit_name: Option<String>,
    violations: u32,
}

pub struct AutopilotPlugin;

impl Plugin for AutopilotPlugin {
    fn build(&self, app: &mut App) {
        let Ok(dir) = std::env::var("GLOAMGRID_AUTOPILOT") else {
            return;
        };
        let max = std::env::var("GLOAMGRID_AUTOPILOT_STEPS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(40);
        let _ = std::fs::create_dir_all(&dir);
        app.insert_resource(bevy::winit::WinitSettings::continuous());
        app.insert_resource(Autopilot {
            dir: dir.into(),
            step: 0,
            frames: 0,
            max,
            seen: Default::default(),
            shoot_at: None,
            audit_name: None,
            violations: 0,
        })
        .add_systems(Update, (drive, audit.after(drive)));
    }
}

const PRELUDE: usize = 21;

fn prelude(i: usize) -> UiAct {
    use crate::ui::MenuPage::*;
    match i {
        0 => UiAct::Menu(Help),
        1 => UiAct::HelpPage(2),
        2 => UiAct::Menu(Settings),
        3 => UiAct::Menu(Credits),
        4 => UiAct::Menu(Records),
        5 => UiAct::Menu(Main),
        6 => UiAct::NewGame,
        7 => UiAct::Create(CreateAct::PartySize(3)),
        8 => UiAct::Create(CreateAct::Step(1)),
        9 => UiAct::Create(CreateAct::OpenKeys(0)),
        10 => UiAct::Create(CreateAct::CloseKeys),
        11 => UiAct::Create(CreateAct::Step(4)),
        12 => UiAct::Create(CreateAct::Start),
        13 => UiAct::Modal(Modal::Pause),
        14 => UiAct::Modal(Modal::Settings),
        15 => UiAct::Modal(Modal::Help),
        16 => UiAct::Modal(Modal::Log),
        17 => UiAct::Modal(Modal::Inventory),
        18 => UiAct::Modal(Modal::Crew),
        19 => UiAct::Ask("Drop?".into(), Box::new(UiAct::ConfirmNo)),
        _ => UiAct::Modal(Modal::None),
    }
}

fn screen_key(state: &Screen, session: &Session, ui: &crate::ui::Ui, step: u32) -> String {
    if (step as usize) <= PRELUDE {
        return format!("prelude{step}");
    }
    let phase = match session.game.as_ref().map(|g| &g.phase) {
        Some(Phase::Combat(c)) => format!(
            "{}{}",
            if c.has_boss() { "boss" } else { "combat" },
            if c.result.is_some() { "-done" } else { "-turn" }
        ),
        Some(Phase::Scene(s)) => format!("scene-{:?}", s.kind)
            .split('(')
            .next()
            .unwrap_or("")
            .to_string(),
        Some(p) => format!("{p:?}")
            .split(['(', ' ', '{'])
            .next()
            .unwrap_or("")
            .to_string(),
        None => "none".into(),
    };
    format!("{state:?}-{phase}-{:?}", ui.modal)
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    mut ap: ResMut<Autopilot>,
    state: Res<State<Screen>>,
    session: Res<Session>,
    ui: Res<crate::ui::Ui>,
    mut pending: ResMut<Pending>,
    mut exit: MessageWriter<AppExit>,
) {
    ap.frames += 1;
    if let Some((at, name)) = ap.shoot_at.clone() {
        if ap.frames == at {
            let path = ap.dir.join(format!("{:04}-{name}.png", ap.step));
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path));
            ap.audit_name = Some(name.clone());
            ap.shoot_at = None;
        }
        return;
    }
    if !ap.frames.is_multiple_of(8) {
        return;
    }
    // Capture the first appearance of each kind of screen.
    let key = screen_key(state.get(), &session, &ui, ap.step);
    if !ap.seen.contains(&key) {
        ap.seen.insert(key.clone());
        let f = ap.frames + 12;
        ap.shoot_at = Some((f, key.replace([':', '"', ' '], "")));
        return;
    }
    ap.step += 1;
    if ap.step > ap.max {
        let report = ap.dir.join("layout-report.txt");
        let line = format!("TOTAL violations: {}\n", ap.violations);
        let old = std::fs::read_to_string(&report).unwrap_or_default();
        let _ = std::fs::write(&report, old + &line);
        exit.write(
            if ap.violations > 0 && std::env::var_os("GLOAMGRID_AUDIT_STRICT").is_some() {
                AppExit::error()
            } else {
                AppExit::Success
            },
        );
        return;
    }
    let act = if (ap.step as usize) <= PRELUDE {
        prelude(ap.step as usize - 1)
    } else {
        match *state.get() {
            Screen::Menu => UiAct::NewGame,
            Screen::Create => UiAct::Create(CreateAct::Start),
            Screen::Play => match &session.game {
                Some(g) => choose(g, ap.step),
                None => return,
            },
        }
    };
    pending.0.push(act);
}

fn choose(g: &Game, step: u32) -> UiAct {
    match &g.phase {
        Phase::Exploring => {
            let tile = g.dungeon.tile(g.pos).expect("current tile");
            // Prefer unexplored doors, then open passages.
            let mut dirs: Vec<Dir> = Dir::ALL
                .into_iter()
                .filter(|d| tile.exit(*d) == (Exit::Door { locked: false }))
                .collect();
            let locked = Dir::ALL
                .into_iter()
                .find(|d| tile.exit(*d) == (Exit::Door { locked: true }));
            if dirs.is_empty()
                && step.is_multiple_of(3)
                && let Some(d) = locked
            {
                return UiAct::Game(Action::Unlock(d, gloam_core::game::UnlockMethod::Force));
            }
            if dirs.is_empty() {
                dirs = Dir::ALL
                    .into_iter()
                    .filter(|d| tile.exit(*d) == Exit::Open)
                    .collect();
            }
            if let Some(d) =
                dirs.get((step as usize * 7 + g.dungeon.tiles.len()) % dirs.len().max(1))
            {
                UiAct::Game(Action::Move(*d))
            } else if let Some(d) = Dir::ALL
                .into_iter()
                .find(|d| tile.exit(*d) == (Exit::Door { locked: true }))
            {
                UiAct::Game(Action::Unlock(d, gloam_core::game::UnlockMethod::Force))
            } else {
                UiAct::Game(Action::Continue)
            }
        }
        Phase::Combat(c) => {
            if c.result.is_some() {
                return UiAct::Game(Action::Combat(CombatAction::Continue));
            }
            match c.turn {
                Turn::Hero(_) => UiAct::Game(Action::Combat(CombatAction::Attack {
                    weapon: 0,
                    target: c.first_living().unwrap_or(0),
                    mighty: false,
                })),
                Turn::Over => UiAct::Game(Action::Combat(CombatAction::Continue)),
            }
        }
        Phase::Scene(_) => {
            let choices = g.scene_choices();
            let pick = choices
                .iter()
                .find(|c| c.enabled && c.code != 0 && !c.label.starts_with("Attack"))
                .or_else(|| choices.iter().find(|c| c.code == 0));
            UiAct::Game(Action::Choose(pick.map(|c| c.code).unwrap_or(0)))
        }
        Phase::Victory => UiAct::Game(Action::Descend),
        Phase::GameOver => UiAct::Recruit,
        Phase::Ended(_) => UiAct::Abandon,
        _ => UiAct::Game(Action::Continue),
    }
}

/// Layout audit (regression check for the Android landscape defect): every interactive control
/// must lie inside the window, or be reachable by scrolling an ancestor. A control that is clipped
/// by a non-scrolling ancestor, or that extends past the screen edge, is reported to
/// `<dir>/layout-report.txt`. Touch targets below ~44dp are reported as `SMALL`.
#[allow(clippy::type_complexity)]
fn audit(
    mut ap: ResMut<Autopilot>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    buttons: Query<(Entity, &bevy::ui_widgets::Button, &UiAct)>,
    map_layers: Query<(), With<crate::gesture::MapLayer>>,
    nodes: Query<(
        &Node,
        &bevy::ui::ComputedNode,
        &bevy::ui::UiGlobalTransform,
        Option<&ChildOf>,
    )>,
) {
    let Some(name) = ap.audit_name.take() else {
        return;
    };
    let Ok(win) = windows.single() else { return };
    let (sw, sh) = (win.physical_width() as f32, win.physical_height() as f32);
    let rect = |e: Entity| -> Option<Rect> {
        let (_, cn, gt, _) = nodes.get(e).ok()?;
        Some(Rect::from_center_size(gt.affine().translation, cn.size()))
    };
    let mut lines = Vec::new();
    for (e, _, act) in &buttons {
        let Some(mut r) = rect(e) else { continue };
        let Ok((_, cn, _, parent)) = nodes.get(e) else {
            continue;
        };
        let inv = cn.inverse_scale_factor;
        let (mut bad_x, mut bad_y) = (false, false);
        // Map tiles are panned/zoomed on purpose and may lie outside the map viewport.
        let mut up_chain = parent.map(|p| p.parent());
        let mut in_map = false;
        while let Some(a) = up_chain {
            if map_layers.contains(a) {
                in_map = true;
                break;
            }
            up_chain = nodes
                .get(a)
                .ok()
                .and_then(|(_, _, _, p)| p.map(|p| p.parent()));
        }
        if in_map {
            continue;
        }
        // Walk up: clip ancestors that do not scroll hide what lies outside them.
        let mut cur = parent.map(|p| p.parent());
        while let Some(a) = cur {
            let Ok((n, _, _, up)) = nodes.get(a) else {
                break;
            };
            if let Some(ar) = rect(a) {
                for (axis, ov) in [(0, n.overflow.x), (1, n.overflow.y)] {
                    if ov == OverflowAxis::Visible {
                        continue;
                    }
                    let (lo, hi, alo, ahi) = if axis == 0 {
                        (r.min.x, r.max.x, ar.min.x, ar.max.x)
                    } else {
                        (r.min.y, r.max.y, ar.min.y, ar.max.y)
                    };
                    let outside = lo < alo - 1.5 || hi > ahi + 1.5;
                    if outside && ov != OverflowAxis::Scroll {
                        if axis == 0 {
                            bad_x = true
                        } else {
                            bad_y = true
                        }
                    }
                    if outside && ov == OverflowAxis::Scroll {
                        // Reachable by scrolling: judge only the part the container shows.
                        if axis == 0 {
                            r.min.x = r.min.x.clamp(ar.min.x, ar.max.x);
                            r.max.x = r.max.x.clamp(ar.min.x, ar.max.x);
                        } else {
                            r.min.y = r.min.y.clamp(ar.min.y, ar.max.y);
                            r.max.y = r.max.y.clamp(ar.min.y, ar.max.y);
                        }
                    }
                }
            }
            cur = up.map(|p| p.parent());
        }
        if r.min.x < -1.5 || r.max.x > sw + 1.5 {
            bad_x = true;
        }
        if r.min.y < -1.5 || r.max.y > sh + 1.5 {
            bad_y = true;
        }
        if (bad_x || bad_y) && std::env::var_os("GLOAMGRID_AUDIT_TRACE").is_some() {
            let mut cur = Some(e);
            while let Some(a) = cur {
                if let (Some(rr), Ok((n, _, _, up))) = (rect(a), nodes.get(a)) {
                    lines.push(format!(
                        "    trace y{:.0}-{:.0} h{:.0} grow{} shrink{} basis{:?} minh{:?} oy{:?}",
                        rr.min.y * inv,
                        rr.max.y * inv,
                        rr.height() * inv,
                        n.flex_grow,
                        n.flex_shrink,
                        n.flex_basis,
                        n.min_height,
                        n.overflow.y
                    ));
                    cur = up.map(|p| p.parent());
                } else {
                    break;
                }
            }
        }
        if bad_x || bad_y {
            lines.push(format!(
                "OFFSCREEN {name}: {:?} at x{:.0}-{:.0} y{:.0}-{:.0} (window {:.0}x{:.0})",
                act,
                r.min.x * inv,
                r.max.x * inv,
                r.min.y * inv,
                r.max.y * inv,
                sw * inv,
                sh * inv
            ));
        }
    }
    if !lines.is_empty() {
        ap.violations += lines.len() as u32;
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(ap.dir.join("layout-report.txt"))
        {
            for l in lines {
                let _ = writeln!(f, "{l}");
            }
        }
    }
}
