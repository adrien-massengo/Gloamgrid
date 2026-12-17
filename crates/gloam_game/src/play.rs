//! In-game screen: layout, dungeon map, party panel, exploration controls, tips and FX.

use crate::gesture::{MapArea, MapCam, MapLayer};
use crate::gfx::{Sprite, SpriteCache};
use crate::layout::Layout;
use crate::persist::Settings;
use crate::theme::*;
use crate::ui::*;
use crate::views;
use crate::widgets::*;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use gloam_core::Game;
use gloam_core::dungeon::{Dir, Exit, Pos, TileKind};
use gloam_core::encounter::Encounter;
use gloam_core::game::{Action, Event, LogLine, PeekMethod, Phase, Tone, UnlockMethod};
use gloam_core::items::{ItemKind, Sigil, WeaponSpecial};
use std::collections::HashMap;

const SIDE_W: f32 = 318.0;

/// Entities that floating numbers attach to, recorded during a rebuild.
#[derive(Default)]
pub struct FxTargets {
    pub enemies: HashMap<u32, Entity>,
    pub heroes: HashMap<usize, Entity>,
}

pub struct Ctx<'a> {
    pub f: &'a Fonts,
    pub g: &'a Game,
    pub ui: &'a Ui,
    pub settings: &'a Settings,
    pub lay: &'a Layout,
}

#[allow(clippy::too_many_arguments)]
pub fn rebuild_play(
    mut commands: Commands,
    mut ui: ResMut<Ui>,
    roots: Query<Entity, With<UiRoot>>,
    fonts: Res<Fonts>,
    session: Res<Session>,
    settings: Res<Settings>,
    mut cache: ResMut<SpriteCache>,
    mut images: ResMut<Assets<Image>>,
    layout: Res<Layout>,
    mut cam: ResMut<MapCam>,
) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    clear_root(&mut commands, &roots);
    let Some(g) = session.game.as_ref() else {
        return;
    };
    cam.follow(g.dungeon.depth, g.pos);
    // Contextual tip for the current situation (recomputed every rebuild).
    ui.tip = None;
    if settings.tips
        && ui.modal == Modal::None
        && let Some((id, msg)) = pick_tip(g)
        && !settings.seen_tips.iter().any(|s| s == id)
    {
        ui.tip = Some((id.to_string(), msg.to_string()));
    }
    let fx = std::mem::take(&mut ui.fx);
    let ctx = Ctx {
        f: &fonts,
        g,
        ui: &ui,
        settings: &settings,
        lay: &layout,
    };
    let mut targets = FxTargets::default();
    commands.spawn(root_node()).with_children(|root| {
        root.spawn(Node {
            width: percent(100),
            height: percent(100),
            min_width: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            padding: safe_padding(&layout),
            ..default()
        })
        .with_children(|screen| {
            top_bar(screen, &ctx);
            if layout.phone() {
                phone_body(screen, &ctx, &mut cache, &mut images, &mut targets, &cam);
            } else {
                wide_body(screen, &ctx, &mut cache, &mut images, &mut targets, &cam);
            }
        });
        if ctx.ui.modal != Modal::None {
            views::modal(root, &ctx, &mut cache, &mut images);
        }
        if let Some((msg, _)) = &ctx.ui.confirm {
            confirm_dialog(root, ctx.f, ctx.lay, msg);
        }
    });
    if !settings.reduce_motion && !settings.fast_combat {
        spawn_fx(&mut commands, &fonts, &fx, &targets, &settings);
    }
}

fn wide_body(
    screen: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
    cam: &MapCam,
) {
    let side_w = if ctx.lay.compact { 300.0 } else { SIDE_W };
    screen
        .spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|body| {
            body.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                // `min_*: 0` is essential: `overflow: clip` keeps the CSS "auto" minimum size, so
                // without it tall content pushes the column past the screen edge.
                min_width: px(0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|main| {
                if let Some((_, tip)) = &ctx.ui.tip
                    && !ctx.lay.compact
                {
                    tip_banner(main, ctx, tip);
                }
                phase_main(main, ctx, cache, images, targets, cam);
            });
            body.spawn((
                Node {
                    width: px(side_w),
                    min_height: px(0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(6)),
                    row_gap: px(6),
                    border: UiRect::left(px(1)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(DIM),
            ))
            .with_children(|side| {
                if ctx.lay.compact {
                    compact_side(side, ctx, cache, images, targets);
                    return;
                }
                party_panel(side, ctx, cache, images, targets);
                // Actions live in their own scroll region: on a short or touch-sized window (tablet
                // landscape, small desktop window) nothing can fall off the bottom of the panel.
                if matches!(ctx.g.phase, Phase::Combat(_)) {
                    // Combat builds its own scrolling attack list.
                    phase_actions(side, ctx);
                    return;
                }
                let (n, sc) = scroll_col();
                side.spawn((n, sc)).with_children(|actions| {
                    if matches!(ctx.g.phase, Phase::Exploring) {
                        explore_actions(actions, ctx);
                    } else {
                        phase_actions(actions, ctx);
                    }
                });
            });
        });
}

/// Landscape-phone side panel: the canvas is only ~360 units tall, so the party is a compact
/// two-column grid (scrolls if the crew is large) and the actions get their own scroll region.
/// Nothing in the panel can be pushed past the screen edge without a way to scroll to it.
fn compact_side(
    side: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
) {
    side.spawn((
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(4),
            row_gap: px(4),
            flex_shrink: 1.0,
            min_height: px(0),
            max_height: px(ctx.lay.h * 0.36),
            overflow: Overflow::scroll_y(),
            ..row()
        },
        bevy::ui_widgets::ScrollArea,
    ))
    .with_children(|party| party_panel(party, ctx, cache, images, targets));
    side.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            ..default()
        },
        BorderColor::all(DIM),
    ))
    .with_children(|actions| match &ctx.g.phase {
        Phase::Exploring => {
            let (n, sc) = scroll_col();
            actions.spawn((n, sc)).with_children(|l| {
                if let Some((_, tip)) = &ctx.ui.tip {
                    tip_banner(l, ctx, tip);
                }
                if let Some(tile) = ctx.g.dungeon.tile(ctx.g.pos) {
                    explore_items(l, ctx, tile);
                }
            });
        }
        Phase::Combat(_) => views::combat_actions(actions, ctx),
        Phase::Scene(_) => {
            let (n, sc) = scroll_col();
            actions
                .spawn((n, sc))
                .with_children(|l| views::scene_choices_ui(l, ctx));
        }
        _ => {
            let (n, sc) = scroll_col();
            actions
                .spawn((n, sc))
                .with_children(|l| phase_actions(l, ctx));
        }
    });
}

/// Portrait layout: content on top, party strip and thumb-reach actions below.
fn phone_body(
    screen: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
    cam: &MapCam,
) {
    let g = ctx.g;
    screen
        .spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        })
        .with_children(|main| {
            if let Some((_, tip)) = &ctx.ui.tip
                && !matches!(g.phase, Phase::Combat(_))
            {
                tip_banner(main, ctx, tip);
            }
            phase_main(main, ctx, cache, images, targets, cam);
        });
    // Party strip.
    party_strip(screen, ctx, cache, images, targets);
    // Bottom action area.
    screen
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(6)),
                row_gap: px(6),
                border: UiRect::top(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(DIM),
        ))
        .with_children(|bar| match &g.phase {
            Phase::Exploring => {
                explore_context(bar, ctx, true);
                bar.spawn(Node {
                    column_gap: px(6),
                    ..row()
                })
                .with_children(|nav| {
                    for (label, act) in [
                        ("Bag", UiAct::Modal(Modal::Inventory)),
                        ("Crew", UiAct::Modal(Modal::Crew)),
                        ("Log", UiAct::Modal(Modal::Log)),
                        ("Menu", UiAct::Modal(Modal::Pause)),
                    ] {
                        nav.spawn(Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            min_width: px(0),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|w| {
                            button(w, ctx.f, label, None, act, BtnKind::Normal, true);
                        });
                    }
                });
            }
            Phase::Combat(_) => views::combat_actions(bar, ctx),
            Phase::Shop(_) => views::shop_phone_bar(bar, ctx),
            _ => phase_actions(bar, ctx),
        });
}

/// The phase-specific main content (map, combat, scene, ...).
#[allow(clippy::too_many_arguments)]
fn phase_main(
    main: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
    cam: &MapCam,
) {
    let g = ctx.g;
    match &g.phase {
        Phase::Exploring => {
            map_view(main, ctx, cache, images, cam);
            if !ctx.lay.phone() {
                log_strip(main, ctx, if ctx.lay.compact { 2 } else { 6 });
            }
        }
        Phase::Scene(_) => views::scene_view(main, ctx, cache, images),
        Phase::Combat(_) => views::combat_view(main, ctx, cache, images, targets),
        Phase::Shop(_) => views::shop_view(main, ctx),
        Phase::LevelUp(r) => views::message_view(main, ctx, "Level up!", &r.lines.join("\n\n")),
        Phase::Victory => views::victory_view(main, ctx, cache, images),
        Phase::GameOver => views::art_message_view(
            main,
            ctx,
            cache,
            images,
            Sprite::Ending(3),
            "The crew has fallen",
            GAME_OVER,
        ),
        Phase::Ended(e) => match e {
            gloam_core::game::Ending::Severed => views::art_message_view(
                main,
                ctx,
                cache,
                images,
                Sprite::Ending(1),
                "The Tap is severed",
                SEVERED,
            ),
            gloam_core::game::Ending::Claimed => views::art_message_view(
                main,
                ctx,
                cache,
                images,
                Sprite::Ending(2),
                "The Heartwell is claimed",
                CLAIMED,
            ),
        },
    }
}

/// Phase-specific action buttons (wide layout side panel / phone action area).
fn phase_actions(side: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let g = ctx.g;
    match &g.phase {
        Phase::Exploring => explore_actions(side, ctx),
        Phase::Combat(_) => views::combat_actions(side, ctx),
        Phase::Shop(_) => views::shop_sell(side, ctx),
        Phase::LevelUp(r) => {
            button(
                side,
                ctx.f,
                if r.then_shop {
                    "To the outfitter"
                } else {
                    "Continue"
                },
                None,
                UiAct::Game(Action::Continue),
                BtnKind::Primary,
                true,
            );
        }
        Phase::Victory => {
            button(
                side,
                ctx.f,
                "Keep exploring",
                Some("Stay in this dungeon. The stairs down remain open."),
                UiAct::Game(Action::Continue),
                BtnKind::Normal,
                true,
            );
            button(
                side,
                ctx.f,
                "Descend deeper",
                Some("A new, harder dungeon awaits."),
                UiAct::Game(Action::Descend),
                BtnKind::Primary,
                true,
            );
        }
        Phase::GameOver => {
            button(
                side,
                ctx.f,
                "Send a new adventurer",
                Some("Same dungeon. Recover the gear of the fallen."),
                UiAct::Recruit,
                BtnKind::Primary,
                true,
            );
            button(
                side,
                ctx.f,
                "End the expedition",
                Some("Record this run and return to the menu."),
                UiAct::Abandon,
                BtnKind::Danger,
                true,
            );
        }
        Phase::Ended(_) => {
            button(
                side,
                ctx.f,
                "Return to the menu",
                None,
                UiAct::Abandon,
                BtnKind::Primary,
                true,
            );
        }
        Phase::Scene(_) => {}
    }
}

fn top_bar(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let g = ctx.g;
    let phone = ctx.lay.phone();
    p.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(8), px(3)),
            border: UiRect::bottom(px(1)),
            flex_shrink: 0.0,
            ..row()
        },
        BackgroundColor(PANEL),
        BorderColor::all(DIM),
    ))
    .with_children(|r| {
        r.spawn(Node {
            flex_shrink: 1.0,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(10),
            ..row()
        })
        .with_children(|l| {
            l.spawn(head(ctx.f, format!("Depth {}", g.dungeon.depth), HEAD, INK));
            l.spawn(text(ctx.f, format!("Scrip {}", g.scrip), BODY, GLOW));
            if !phone {
                l.spawn(text(
                    ctx.f,
                    format!(
                        "Explored {}   Kills {}",
                        g.dungeon.tiles.len(),
                        g.stats.kills
                    ),
                    BODY,
                    SHADE,
                ));
            }
            if g.dungeon.boss_defeated {
                l.spawn(text(ctx.f, "Boss slain", BODY, GLOW));
            }
        });
        r.spawn(row()).with_children(|b| {
            if !phone {
                icon_button(b, ctx.f, "Bag", UiAct::Modal(Modal::Inventory), true);
                icon_button(b, ctx.f, "Log", UiAct::Modal(Modal::Log), true);
            } else if !matches!(g.phase, Phase::Exploring) {
                icon_button(b, ctx.f, "Log", UiAct::Modal(Modal::Log), true);
            }
            if !phone || !matches!(g.phase, Phase::Exploring) {
                icon_button(b, ctx.f, "Menu", UiAct::Modal(Modal::Pause), true);
            }
        });
    });
}

fn tip_banner(p: &mut ChildSpawnerCommands, ctx: &Ctx, tip: &str) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(8), px(4)),
            margin: UiRect::all(px(4)),
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        },
        BackgroundColor(Color::srgb(0.12, 0.11, 0.08)),
        BorderColor::all(GLOW),
    ))
    .with_children(|r| {
        r.spawn((
            text(ctx.f, tip, SMALL, INK),
            Node {
                flex_shrink: 1.0,
                flex_grow: 1.0,
                ..default()
            },
        ));
        icon_button(r, ctx.f, "Got it", UiAct::DismissTip, true);
    });
}

pub fn tone_color(t: Tone) -> Color {
    match t {
        Tone::Info => SHADE,
        Tone::Roll => DIM.mix(&SHADE, 0.5),
        Tone::Good | Tone::Story => INK,
        Tone::Bad | Tone::Danger => ACCENT_HI,
        Tone::Loot => GLOW,
    }
}

pub fn visible_log<'a>(ctx: &'a Ctx, n: usize) -> Vec<&'a LogLine> {
    let mut lines: Vec<&LogLine> = ctx
        .g
        .log
        .iter()
        .rev()
        .filter(|l| ctx.settings.show_rolls || l.tone != Tone::Roll)
        .take(n)
        .collect();
    lines.reverse();
    lines
}

pub fn log_strip(p: &mut ChildSpawnerCommands, ctx: &Ctx, n: usize) {
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            padding: UiRect::axes(px(8), px(4)),
            border: UiRect::top(px(1)),
            height: px(n as f32 * 19.0 + 10.0),
            flex_shrink: 0.0,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BG),
        BorderColor::all(DIM),
    ))
    .with_children(|c| {
        for l in visible_log(ctx, n) {
            c.spawn(text(ctx.f, &l.text, SMALL, tone_color(l.tone)));
        }
    });
}

// ---- Map ---------------------------------------------------------------------------------------

fn exit_mask(exits: &[Exit; 4]) -> [bool; 4] {
    [0, 1, 2, 3].map(|i| exits[i] != Exit::Wall)
}

fn encounter_icon(g: &Game, p: Pos, enc: &Encounter) -> Option<&'static str> {
    Some(match enc {
        Encounter::Monsters { enemies, .. } if !enemies.is_empty() => "skull",
        Encounter::Boss { enemies, .. } if !enemies.is_empty() => "boss",
        Encounter::Contact { state, .. } if !state.gone => "contact",
        Encounter::Site { state, .. } if !state.resolved => "site",
        Encounter::Treasure { item: Some(_), .. } => "chest",
        _ if g.floor.get(&p).is_some_and(|f| !f.is_empty()) => "bag",
        _ => return None,
    })
}

/// Tiles reachable from the party over explored passages (tap-to-move targets).
fn reachable(g: &Game) -> std::collections::HashSet<Pos> {
    let mut seen = std::collections::HashSet::from([g.pos]);
    let mut queue = std::collections::VecDeque::from([g.pos]);
    while let Some(p) = queue.pop_front() {
        let Some(t) = g.dungeon.tile(p) else { continue };
        for d in Dir::ALL {
            let n = p.step(d);
            if t.exit(d) == Exit::Open && g.dungeon.tiles.contains_key(&n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

fn map_view(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    cam: &MapCam,
) {
    let g = ctx.g;
    let here = g.pos;
    let phone = ctx.lay.phone();
    let touch = ctx.lay.touch;
    let t_size: f32 = if phone { 112.0 } else { 96.0 };
    let reach = reachable(g);
    let can_act = matches!(g.phase, Phase::Exploring);
    p.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BG),
        MapArea,
        Hovered::default(),
    ))
    .with_children(|area| {
        // Zero-size anchor at the centre; tiles are offset from the party's tile. Pan/zoom is
        // applied to this node by `gesture::apply_map_cam` without rebuilding the screen.
        area.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                width: px(0),
                height: px(0),
                ..default()
            },
            UiTransform {
                translation: Val2::px(cam.pan.x, cam.pan.y),
                scale: Vec2::splat(cam.zoom),
                ..default()
            },
            MapLayer,
        ))
        .with_children(|anchor| {
            let t = t_size;
            for (pos, tile) in &g.dungeon.tiles {
                let dx = (pos.x - here.x) as f32 * t;
                let dy = (pos.y - here.y) as f32 * t;
                if dx.abs() > t * 14.0 || dy.abs() > t * 14.0 {
                    continue;
                }
                let kind = match tile.kind {
                    TileKind::Entrance => 0,
                    TileKind::Room => 1,
                    TileKind::Corridor => 2,
                };
                let img = cache.get(
                    images,
                    Sprite::Tile(
                        (g.dungeon.depth.clamp(1, 5) - 1) as u8,
                        kind,
                        exit_mask(&tile.exits),
                        tile.variant % 8,
                    ),
                );
                let mut node = ImageNode::new(img);
                if tile.peeked {
                    node.color = Color::srgba(1.0, 1.0, 1.0, 0.35);
                } else if *pos != here && !tile.visited {
                    node.color = Color::srgba(1.0, 1.0, 1.0, 0.6);
                }
                // Any explored tile connected by passages is tappable: tap-to-move.
                let mut e = anchor.spawn((
                    node,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(dx - t / 2.0),
                        top: px(dy - t / 2.0),
                        width: px(t),
                        height: px(t),
                        ..default()
                    },
                ));
                if can_act && *pos != here && reach.contains(pos) {
                    e.insert((bevy::ui_widgets::Button, UiAct::GoTo(*pos)));
                }
                if let Some(icon) = encounter_icon(g, *pos, &tile.encounter) {
                    let ic = cache.get(images, Sprite::Icon(icon));
                    let danger = icon == "boss" || icon == "skull";
                    let sz = if touch { 30.0 } else { 24.0 };
                    anchor
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(dx + t / 2.0 - sz - 4.0),
                                top: px(dy - t / 2.0 + 4.0),
                                width: px(sz),
                                height: px(sz),
                                padding: UiRect::all(px(2)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(sz)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.02, 0.02, 0.06, 0.85)),
                            BorderColor::all(if danger { ACCENT_HI } else { GLOW }),
                        ))
                        .with_child((
                            ImageNode::new(ic).with_color(if danger { ACCENT_HI } else { INK }),
                            Node {
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                        ));
                }
                // Doors to the unknown.
                for d in Dir::ALL {
                    if let Exit::Door { locked } = tile.exit(d) {
                        let (ox, oy) = d.delta();
                        let cx = dx + ox as f32 * t / 2.0;
                        let cy = dy + oy as f32 * t / 2.0;
                        let ic = cache.get(images, Sprite::Door(locked));
                        let dsz = if touch { 34.0 } else { 26.0 };
                        let hit = if *pos == here && !locked && can_act {
                            // Generous invisible hit area around the door sprite.
                            if touch { 58.0 } else { 40.0 }
                        } else {
                            dsz
                        };
                        let mut e = anchor.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(cx - hit / 2.0),
                                top: px(cy - hit / 2.0),
                                width: px(hit),
                                height: px(hit),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ));
                        e.with_child((
                            ImageNode::new(ic),
                            Node {
                                width: px(dsz),
                                height: px(dsz),
                                ..default()
                            },
                        ));
                        if *pos == here && !locked && can_act {
                            e.insert((bevy::ui_widgets::Button, UiAct::Game(Action::Move(d))));
                        }
                    }
                }
            }
            // The party.
            let leader = &g.heroes[g.leader_index()];
            let img = cache.get(
                images,
                Sprite::Hero(leader.appearance.seed, leader.archetype as u8),
            );
            let ms = if touch { 56.0 } else { 44.0 };
            anchor
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-ms / 2.0),
                        top: px(-ms / 2.0 - 2.0),
                        width: px(ms),
                        height: px(ms),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(ms)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.08, 0.14, 0.7)),
                    BorderColor::all(CYAN),
                ))
                .with_child((
                    ImageNode::new(img),
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                ));
        });
        map_overlays(area, ctx);
    });
}

/// Zoom/recentre buttons, the optional movement pad and a short log, floating over the map.
fn map_overlays(area: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let f = ctx.f;
    let g = ctx.g;
    let phone = ctx.lay.phone();
    // Zoom column (top right).
    area.spawn(Node {
        position_type: PositionType::Absolute,
        right: px(6),
        top: px(6),
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    })
    .with_children(|c| {
        icon_button(c, f, "+", UiAct::MapZoom(1.25), true);
        icon_button(c, f, "-", UiAct::MapZoom(0.8), true);
        icon_button(c, f, "Ctr", UiAct::MapRecenter, true);
    });
    // Last log lines (bottom left), non-interactive.
    let lines = if phone { visible_log(ctx, 2) } else { vec![] };
    if !lines.is_empty() {
        area.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(6),
                bottom: px(6),
                max_width: if phone && ctx.settings.dpad {
                    percent(54)
                } else {
                    percent(70)
                },
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(4)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.02, 0.06, 0.78)),
            Pickable::IGNORE,
        ))
        .with_children(|l| {
            for line in lines {
                l.spawn((
                    text(f, &line.text, SMALL, tone_color(line.tone)),
                    Pickable::IGNORE,
                ));
            }
        });
    }
    // Movement pad (bottom right).
    if (phone || ctx.lay.compact) && ctx.settings.dpad && matches!(g.phase, Phase::Exploring) {
        let Some(tile) = g.dungeon.tile(g.pos) else {
            return;
        };
        area.spawn((Node {
            position_type: PositionType::Absolute,
            right: px(6),
            bottom: px(6),
            display: Display::Grid,
            grid_template_columns: vec![GridTrack::px(52.0); 3],
            grid_template_rows: vec![GridTrack::px(52.0); 2],
            column_gap: px(4),
            row_gap: px(4),
            ..default()
        },))
            .with_children(|grid| {
                let mut cell = |d: Option<(Dir, &str)>| {
                    let Some((d, label)) = d else {
                        grid.spawn(Node::default());
                        return;
                    };
                    let exit = tile.exit(d);
                    let ok = !matches!(exit, Exit::Wall | Exit::Door { locked: true });
                    let danger = g
                        .dungeon
                        .tile(g.pos.step(d))
                        .is_some_and(|t| t.encounter.is_hostile());
                    grid.spawn(Node {
                        width: px(52),
                        height: px(52),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|w| {
                        let e = button(
                            w,
                            f,
                            label,
                            None,
                            UiAct::Game(Action::Move(d)),
                            if danger {
                                BtnKind::Danger
                            } else {
                                BtnKind::Normal
                            },
                            ok,
                        );
                        w.commands().entity(e).insert(Node {
                            width: percent(100),
                            height: percent(100),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(px(1)),
                            ..default()
                        });
                    });
                };
                cell(None);
                cell(Some((Dir::N, "N")));
                cell(None);
                cell(Some((Dir::W, "W")));
                cell(Some((Dir::S, "S")));
                cell(Some((Dir::E, "E")));
            });
    }
}

// ---- Party panel -------------------------------------------------------------------------------

fn party_panel(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
) {
    let g = ctx.g;
    let active = match &g.phase {
        Phase::Combat(c) => match c.turn {
            gloam_core::combat::Turn::Hero(h) => Some(h),
            _ => None,
        },
        _ => None,
    };
    let leader = g.leader_index();
    for (i, h) in g.heroes.iter().enumerate() {
        let highlight = if active.is_some() {
            active == Some(i)
        } else {
            leader == i
        };
        let mut e = p.spawn((
            Node {
                padding: UiRect::all(px(4)),
                border: UiRect::all(px(1)),
                column_gap: px(6),
                align_items: AlignItems::Center,
                width: if !ctx.lay.compact {
                    auto()
                } else if g.heroes.len() >= 3 {
                    percent(32)
                } else {
                    percent(49)
                },
                min_width: px(0),
                overflow: Overflow::clip(),
                ..row()
            },
            BackgroundColor(if h.alive { PANEL_HI } else { BG }),
            BorderColor::all(if highlight { GLOW } else { DIM }),
        ));
        if h.alive && active.is_none() && g.heroes.iter().filter(|x| x.alive).count() > 1 {
            e.insert((
                bevy::ui_widgets::Button,
                UiAct::Game(Action::SelectLeader(i)),
            ));
        }
        let id = e.id();
        targets.heroes.insert(i, id);
        e.with_children(|card| {
            let img = cache.get(images, Sprite::Hero(h.appearance.seed, h.archetype as u8));
            card.spawn((
                ImageNode::new(img).with_color(if h.alive { Color::WHITE } else { DIM }),
                Node {
                    width: px(if ctx.lay.compact { 30 } else { 38 }),
                    height: px(if ctx.lay.compact { 30 } else { 38 }),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            card.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: px(0),
                ..default()
            })
            .with_children(|c| {
                c.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|r| {
                    r.spawn(head(
                        ctx.f,
                        &h.name,
                        if ctx.lay.compact {
                            HEAD - 5.0
                        } else {
                            HEAD - 2.0
                        },
                        if h.alive { INK } else { DIM },
                    ));
                    if !ctx.lay.compact || !h.alive {
                        r.spawn(text(
                            ctx.f,
                            if h.alive {
                                format!("Lv{}", h.level)
                            } else {
                                "DEAD".into()
                            },
                            SMALL,
                            if h.alive { SHADE } else { ACCENT },
                        ));
                    }
                });
                if h.alive {
                    if ctx.lay.compact {
                        hp_bar_fluid(c, ctx.f, h.hp, h.max_hp);
                    } else {
                        hp_bar(c, ctx.f, h.hp, h.max_hp, 150.0);
                    }
                    let a = &h.abilities;
                    let luck = if h.luck_armed {
                        format!("Luck {} (armed)", h.luck)
                    } else {
                        format!("Luck {}", h.luck)
                    };
                    if !ctx.lay.compact {
                        c.spawn(text(
                            ctx.f,
                            format!(
                                "BRN{:+} REF{:+} FOC{:+} GRT{:+}  {luck}",
                                a.brawn, a.reflex, a.focus, a.grit
                            ),
                            SMALL - 1.0,
                            SHADE,
                        ));
                    }
                    if !h.conditions.is_empty() {
                        let cs: Vec<String> = h.conditions.iter().map(|c| c.name()).collect();
                        c.spawn(text(ctx.f, cs.join(", "), SMALL - 1.0, ACCENT_HI));
                    }
                }
            });
        });
    }
    if !g.companions.is_empty() {
        let allies: Vec<String> = g
            .companions
            .iter()
            .map(|c| {
                if c.damage.is_some() {
                    format!("{} {}/{}", c.name, c.hp, c.max_hp)
                } else {
                    c.name.clone()
                }
            })
            .collect();
        p.spawn((
            text(ctx.f, format!("Allies: {}", allies.join(", ")), SMALL, INK),
            Node {
                width: percent(100),
                ..default()
            },
        ));
    }
}

/// Compact horizontal party strip for the phone layout: one card per hero, HP always visible.
fn party_strip(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
) {
    let g = ctx.g;
    let f = ctx.f;
    let active = match &g.phase {
        Phase::Combat(c) => match c.turn {
            gloam_core::combat::Turn::Hero(h) => Some(h),
            _ => None,
        },
        _ => None,
    };
    let leader = g.leader_index();
    let multi = g.heroes.iter().filter(|x| x.alive).count() > 1;
    p.spawn(Node {
        column_gap: px(4),
        padding: UiRect::axes(px(4), px(4)),
        flex_shrink: 0.0,
        ..row()
    })
    .with_children(|strip| {
        for (i, h) in g.heroes.iter().enumerate() {
            let highlight = if active.is_some() {
                active == Some(i)
            } else {
                leader == i
            };
            let mut e = strip.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(4)),
                    row_gap: px(2),
                    border: UiRect::all(px(if highlight { 2.0 } else { 1.0 })),
                    ..default()
                },
                BackgroundColor(if h.alive { PANEL_HI } else { BG }),
                BorderColor::all(if highlight { GLOW } else { DIM }),
            ));
            if h.alive && active.is_none() && multi {
                e.insert((
                    bevy::ui_widgets::Button,
                    UiAct::Game(Action::SelectLeader(i)),
                ));
            }
            targets.heroes.insert(i, e.id());
            e.with_children(|card| {
                card.spawn(Node {
                    column_gap: px(4),
                    ..row()
                })
                .with_children(|top| {
                    let img = cache.get(images, Sprite::Hero(h.appearance.seed, h.archetype as u8));
                    top.spawn((
                        ImageNode::new(img).with_color(if h.alive { Color::WHITE } else { DIM }),
                        Node {
                            width: px(30),
                            height: px(30),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    top.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        min_width: px(0),
                        overflow: Overflow::clip(),
                        ..default()
                    })
                    .with_children(|n| {
                        n.spawn(head(
                            f,
                            &h.name,
                            HEAD - 3.0,
                            if h.alive { INK } else { DIM },
                        ));
                        n.spawn(text(
                            f,
                            if h.alive {
                                format!("Lv{}  Luck {}", h.level, h.luck)
                            } else {
                                "DEAD".into()
                            },
                            SMALL - 2.0,
                            if h.alive { SHADE } else { ACCENT },
                        ));
                    });
                });
                if h.alive {
                    hp_bar_fluid(card, f, h.hp, h.max_hp);
                    if !h.conditions.is_empty() {
                        let cs: Vec<String> = h.conditions.iter().map(|c| c.name()).collect();
                        card.spawn(text(f, cs.join(", "), SMALL - 3.0, ACCENT_HI));
                    }
                }
            });
        }
    });
}

/// HP bar that fills its parent's width, with the numbers over it.
pub fn hp_bar_fluid(p: &mut ChildSpawnerCommands, f: &Fonts, hp: i32, max: i32) {
    let frac = (hp.max(0) as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    p.spawn((
        Node {
            width: percent(100),
            height: px(16),
            border: UiRect::all(px(1)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(SHADE),
        BackgroundColor(BG),
    ))
    .with_children(|b| {
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(frac * 100.0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(if frac <= 0.34 {
                ACCENT
            } else {
                Color::srgb(0.1, 0.55, 0.45)
            }),
        ));
        b.spawn(text(f, format!("{hp}/{max}"), SMALL - 2.0, INK));
    });
}

pub fn hp_bar(p: &mut ChildSpawnerCommands, f: &Fonts, hp: i32, max: i32, width: f32) {
    let frac = (hp.max(0) as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    p.spawn(row()).with_children(|r| {
        r.spawn((
            Node {
                width: px(width),
                height: px(8),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(SHADE),
            BackgroundColor(BG),
        ))
        .with_child((
            Node {
                width: percent(frac * 100.0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(if frac <= 0.34 { ACCENT_HI } else { INK }),
        ));
        r.spawn(text(f, format!("{hp}/{max}"), SMALL, INK));
    });
}

// ---- Exploration actions -------------------------------------------------------------------------

fn explore_actions(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let g = ctx.g;
    let Some(tile) = g.dungeon.tile(g.pos) else {
        return;
    };
    let f = ctx.f;
    let _ = tile;
    p.spawn(head(f, "Move", HEAD - 2.0, SHADE));
    // Direction cross.
    p.spawn(Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
        column_gap: px(4),
        row_gap: px(4),
        ..default()
    })
    .with_children(|grid| {
        let cell = |grid: &mut ChildSpawnerCommands, d: Option<Dir>| {
            let Some(d) = d else {
                grid.spawn(Node::default());
                return;
            };
            let exit = tile.exit(d);
            let beyond = g.dungeon.tile(g.pos.step(d));
            let what = match exit {
                Exit::Wall => "wall",
                Exit::Door { locked: true } => "locked",
                Exit::Door { .. } if beyond.is_some() => "door (seen)",
                Exit::Door { .. } => "door",
                Exit::Open => {
                    if beyond.is_some_and(|t| t.encounter.is_hostile()) {
                        "danger!"
                    } else {
                        "passage"
                    }
                }
            };
            let label = match d {
                Dir::N => "North",
                Dir::E => "East",
                Dir::S => "South",
                Dir::W => "West",
            };
            let kind = if what == "danger!" {
                BtnKind::Danger
            } else {
                BtnKind::Normal
            };
            button(
                grid,
                f,
                label,
                Some(what),
                UiAct::Game(Action::Move(d)),
                kind,
                !matches!(exit, Exit::Wall | Exit::Door { locked: true }),
            );
        };
        cell(grid, None);
        cell(grid, Some(Dir::N));
        cell(grid, None);
        cell(grid, Some(Dir::W));
        grid.spawn(Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child(text(
            f,
            if g.pos == gloam_core::dungeon::ENTRANCE {
                "lift"
            } else {
                "you"
            },
            SMALL,
            DIM,
        ));
        cell(grid, Some(Dir::E));
        cell(grid, None);
        cell(grid, Some(Dir::S));
        cell(grid, None);
    });

    if let Some(tile) = g.dungeon.tile(g.pos) {
        explore_items(p, ctx, tile);
    }
}

/// Context actions for the current chamber: interact, search, locked doors, peek, descend.
/// `fixed` = phone bottom bar (height-limited scroll area that takes no space when empty).
fn explore_context(p: &mut ChildSpawnerCommands, ctx: &Ctx, fixed: bool) {
    let g = ctx.g;
    let Some(tile) = g.dungeon.tile(g.pos) else {
        return;
    };
    let node = if fixed {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            max_height: px((ctx.lay.h * 0.3).max(120.0)),
            flex_shrink: 1.0,
            overflow: Overflow::scroll_y(),
            ..default()
        }
    } else {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            ..default()
        }
    };
    p.spawn((node, bevy::ui_widgets::ScrollArea))
        .with_children(|list| explore_items(list, ctx, tile));
}

/// The contents of the explore context list (shared by the phone bar, wide panel and landscape panel).
fn explore_items(list: &mut ChildSpawnerCommands, ctx: &Ctx, tile: &gloam_core::dungeon::Tile) {
    let g = ctx.g;
    let f = ctx.f;

    // Interactions in this tile.
    if let Some(kind) = g.interaction_here() {
        let name = match kind {
            gloam_core::game::SceneKind::Contact(id) => {
                gloam_core::scenario::get(gloam_core::scenario::Kind::Contact, id)
                    .name
                    .to_string()
            }
            gloam_core::game::SceneKind::Site(id) => {
                gloam_core::scenario::get(gloam_core::scenario::Kind::Site, id)
                    .name
                    .to_string()
            }
            _ => "Treasure".into(),
        };
        button(
            list,
            f,
            format!("Interact: {name}"),
            None,
            UiAct::Game(Action::Interact),
            BtnKind::Primary,
            true,
        );
    }
    if let Some(items) = g.floor.get(&g.pos).filter(|i| !i.is_empty()) {
        button(
            list,
            f,
            format!("Search the floor ({})", items.len()),
            None,
            UiAct::Game(Action::Search),
            BtnKind::Normal,
            true,
        );
    }
    // Locked doors.
    let has = |k: fn(&ItemKind) -> bool| g.find_item(|i| k(&i.kind)).is_some();
    for d in Dir::ALL {
        if tile.exit(d) != (Exit::Door { locked: true }) {
            continue;
        }
        list.spawn(text(
            f,
            format!("Locked door ({}):", d.name()),
            SMALL,
            SHADE,
        ));
        list.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(4),
            ..row()
        })
        .with_children(|r| {
            if has(|k| *k == ItemKind::AccessChit) {
                button(
                    r,
                    f,
                    "Access chit",
                    Some("50% burns out"),
                    UiAct::Game(Action::Unlock(d, UnlockMethod::Chit)),
                    BtnKind::Normal,
                    true,
                );
            }
            if has(|k| *k == ItemKind::OverrideKey) {
                button(
                    r,
                    f,
                    "Override key",
                    None,
                    UiAct::Game(Action::Unlock(d, UnlockMethod::Override)),
                    BtnKind::Normal,
                    true,
                );
            }
            if has(|k| *k == ItemKind::BypassRig) {
                button(
                    r,
                    f,
                    "Bypass rig",
                    Some("FOC DR10"),
                    UiAct::Game(Action::Unlock(d, UnlockMethod::Bypass)),
                    BtnKind::Normal,
                    true,
                );
            }
            button(
                r,
                f,
                "Force",
                Some("BRN DR14, fail: d2 dmg"),
                UiAct::Game(Action::Unlock(d, UnlockMethod::Force)),
                BtnKind::Danger,
                true,
            );
        });
    }
    // Peeking.
    let methods: Vec<(PeekMethod, &str)> = [
        (PeekMethod::Scout, "drone scouts"),
        (PeekMethod::Lens, "lumen lens"),
        (PeekMethod::Probe, "scout drone"),
    ]
    .into_iter()
    .filter(|(m, _)| g.can_peek(*m))
    .collect();
    if let Some((m, label)) = methods.first() {
        for d in Dir::ALL {
            if matches!(tile.exit(d), Exit::Door { .. }) && g.dungeon.tile(g.pos.step(d)).is_none()
            {
                button(
                    list,
                    f,
                    format!("Peek {} ({label})", d.name()),
                    Some("See what waits before entering"),
                    UiAct::Game(Action::Peek(d, *m)),
                    BtnKind::Quiet,
                    true,
                );
            }
        }
    }
    // Breaching tool.
    let pick = g.find_item(|i| matches!(&i.kind, ItemKind::Weapon(w) if matches!(w.special, Some(WeaponSpecial::BreachCharge { charges }) if charges > 0)));
    if pick.is_some() {
        for d in Dir::ALL {
            if tile.exit(d) == Exit::Wall
                && !(g.pos == gloam_core::dungeon::ENTRANCE && d == Dir::S)
            {
                button(
                    list,
                    f,
                    format!("Breach {} wall", d.name()),
                    None,
                    UiAct::Game(Action::BreakWall(d)),
                    BtnKind::Quiet,
                    true,
                );
            }
        }
    }
    // Lantern Ward chip.
    for (h, hero) in g.heroes.iter().enumerate().filter(|(_, h)| h.alive) {
        for (i, s) in hero.chips.iter().enumerate() {
            if let ItemKind::Chip(sc) = &s.kind
                && sc.sigil == Sigil::LanternWard
                && !g.flags.lumen_ward
            {
                button(
                    list,
                    f,
                    format!("{}: run Lantern Ward", hero.name),
                    Some(&format!(
                        "FOC DR{}: ward against the next monsters",
                        sc.dr()
                    )),
                    UiAct::Game(Action::CastLight { hero: h, chip: i }),
                    BtnKind::Quiet,
                    true,
                );
            }
        }
    }
    if g.flags.lumen_ward {
        list.spawn(text(f, "A wall of light shields you.", SMALL, GLOW));
    }
    if g.flags.cloak_tiles > 0 {
        list.spawn(text(
            f,
            format!(
                "Ghostcloak: unnoticed for {} more chambers.",
                g.flags.cloak_tiles
            ),
            SMALL,
            GLOW,
        ));
    }
    if g.dungeon.boss_defeated {
        button(
            list,
            f,
            "Descend deeper",
            Some(&format!(
                "Depth {} - monsters grow tougher",
                g.dungeon.depth + 1
            )),
            UiAct::Game(Action::Descend),
            BtnKind::Primary,
            true,
        );
    }
}

// ---- Tips ----------------------------------------------------------------------------------------

fn pick_tip(g: &Game) -> Option<(&'static str, &'static str)> {
    match &g.phase {
        Phase::Exploring => {
            let tile = g.dungeon.tile(g.pos)?;
            if tile.exits.contains(&Exit::Door { locked: true }) {
                return Some((
                    "locked",
                    "A locked door. Use an access chit or bypass rig if you have one - or Force it with Brawn (DR 14). Failure hurts.",
                ));
            }
            if g.stats.tiles_entered == 0 {
                return Some((
                    "explore",
                    "Choose a direction (or tap a door on the map, or use arrow keys/WASD). Behind every door: a new chamber and a new encounter. Bag = inventory.",
                ));
            }
            if g.heroes.iter().any(|h| h.alive && h.hp * 3 <= h.max_hp) {
                return Some((
                    "lowhp",
                    "Wounded! Use a stim or eat a nutrient brick from the Bag. At 0 HP a d6 decides life (4-6) or death.",
                ));
            }
            None
        }
        Phase::Combat(_) => Some((
            "combat",
            "Combat: tap an enemy to target it, then attack. Melee uses BRN, ranged uses FOC. Arm Luck to reroll your next failure. Escape always works, but may cost a hit.",
        )),
        Phase::Scene(s) => match s.kind {
            gloam_core::game::SceneKind::Contact(_) => Some((
                "contact",
                "Contacts deal in favours and scrip. Read each option's hint: some need items, some a Focus test. You can always leave and return.",
            )),
            _ => None,
        },
        Phase::LevelUp(_) => Some((
            "level",
            "Level up! Every living hero grows stronger. Next, the outfitter: buy anything and sell at full price.",
        )),
        _ => None,
    }
}

// ---- FX ------------------------------------------------------------------------------------------

#[derive(Component)]
pub struct Floater {
    t: f32,
    delay: f32,
}

/// Brief red wash when the crew is hurt (skipped with "reduce flashes").
#[derive(Component)]
pub struct Flash {
    t: f32,
}

#[derive(Component)]
pub struct Shake {
    t: f32,
}

fn spawn_fx(
    commands: &mut Commands,
    fonts: &Fonts,
    fx: &[Event],
    targets: &FxTargets,
    settings: &Settings,
) {
    if !settings.reduce_flash && fx.iter().any(|e| matches!(e, Event::HeroHurt { .. })) {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::srgba(0.85, 0.1, 0.25, 0.22)),
            Pickable::IGNORE,
            GlobalZIndex(40),
            Flash { t: 0.0 },
        ));
    }
    let mut n = 0.0;
    for e in fx {
        let (target, label, color) = match e {
            Event::EnemyHurt { enemy, amount } => {
                (targets.enemies.get(enemy), format!("-{amount}"), INK)
            }
            Event::Miss { enemy } => (targets.enemies.get(enemy), "miss".into(), SHADE),
            Event::EnemyDied { enemy } => (targets.enemies.get(enemy), "slain".into(), GLOW),
            Event::HeroHurt { hero, amount } => {
                (targets.heroes.get(hero), format!("-{amount}"), ACCENT_HI)
            }
            Event::HeroDodged { hero } => (targets.heroes.get(hero), "dodge".into(), SHADE),
            Event::HeroHealed { hero, amount } => {
                (targets.heroes.get(hero), format!("+{amount}"), GLOW)
            }
            _ => continue,
        };
        let Some(&target) = target else { continue };
        let delay = n * 0.18;
        n += 1.0;
        commands.entity(target).with_child((
            Floater { t: 0.0, delay },
            Node {
                position_type: PositionType::Absolute,
                right: px(6),
                top: px(2),
                ..default()
            },
            text(fonts, label, TITLE, color.with_alpha(0.0)),
            GlobalZIndex(50),
        ));
        if settings.screen_shake && matches!(e, Event::HeroHurt { .. } | Event::EnemyHurt { .. }) {
            commands.entity(target).insert(Shake { t: -delay });
        }
    }
}

pub fn animate_fx(
    time: Res<Time>,
    mut commands: Commands,
    mut floaters: Query<(Entity, &mut Floater, &mut Node, &mut TextColor), Without<Shake>>,
    mut shakes: Query<(Entity, &mut Shake, &mut UiTransform)>,
    mut flashes: Query<(Entity, &mut Flash, &mut BackgroundColor)>,
) {
    let dt = time.delta_secs();
    for (e, mut fl, mut bg) in &mut flashes {
        fl.t += dt;
        bg.0 = bg.0.with_alpha((0.22 * (1.0 - fl.t / 0.28)).max(0.0));
        if fl.t > 0.28 {
            commands.entity(e).despawn();
        }
    }
    for (e, mut f, mut node, mut color) in &mut floaters {
        f.t += dt;
        let t = f.t - f.delay;
        if t < 0.0 {
            continue;
        }
        node.top = px(2.0 - t * 30.0);
        color.0 = color
            .0
            .with_alpha((1.0 - (t - 0.6).max(0.0) / 0.5).clamp(0.0, 1.0));
        if t > 1.1 {
            commands.entity(e).despawn();
        }
    }
    for (e, mut s, mut tr) in &mut shakes {
        s.t += dt;
        if s.t < 0.0 {
            continue;
        }
        if s.t > 0.3 {
            tr.translation = Val2::ZERO;
            commands.entity(e).remove::<Shake>();
        } else {
            let amp = 5.0 * (1.0 - s.t / 0.3);
            tr.translation = Val2::px((s.t * 90.0).sin() * amp, 0.0);
        }
    }
}

const GAME_OVER: &str = "The last light in your crew's lamps gutters out. Their gear lies where they fell.\n\nAnother delver may still descend: a new recruit enters this same sector, with everything you mapped still in place - and the belongings of the fallen waiting to be recovered.";
const SEVERED: &str = "You drive the cutter through the Tap. The lattice screams, then goes quiet; the Hush drains from Kethra's walls like a held breath let go.\n\nThe lumen dims across the megacity. Lights fail, lifts stall, and for the first time in a century the people below see an honest dark - and then, far above, a grey and real dawn.\n\nThe city will have to learn to live without its borrowed light. You gave it the chance.";
const CLAIMED: &str = "You seat your key in the Tap and the Heartwell answers. The Hush bends, and the lattice bends with it, to the shape of your will.\n\nThe Concord's towers blaze gold. Kethra will have its light forever, and a single hand on every switch. Yours.\n\nThere will be order. There will be no door left unwatched.";
