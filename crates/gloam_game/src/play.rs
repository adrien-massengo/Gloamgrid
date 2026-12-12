//! In-game screen: layout, dungeon map, party panel, exploration controls, tips and FX.

use crate::gfx::{Sprite, SpriteCache};
use crate::persist::Settings;
use crate::theme::*;
use crate::ui::*;
use crate::views;
use bevy::prelude::*;
use gloam_core::Game;
use gloam_core::dungeon::{Dir, Exit, Pos, TileKind};
use gloam_core::encounter::Encounter;
use gloam_core::game::{Action, Event, LogLine, PeekMethod, Phase, Tone, UnlockMethod};
use gloam_core::items::{ItemKind, Sigil, WeaponSpecial};
use std::collections::HashMap;

const T: f32 = 96.0;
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
) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    clear_root(&mut commands, &roots);
    let Some(g) = session.game.as_ref() else {
        return;
    };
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
    };
    let mut targets = FxTargets::default();
    commands.spawn(root_node()).with_children(|root| {
        top_bar(root, &ctx);
        root.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|body| {
            // Main area
            body.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|main| {
                if let Some((_, tip)) = &ctx.ui.tip {
                    tip_banner(main, &ctx, tip);
                }
                match &g.phase {
                    Phase::Exploring => {
                        map_view(main, &ctx, &mut cache, &mut images);
                        log_strip(main, &ctx, 6);
                    }
                    Phase::Scene(_) => views::scene_view(main, &ctx, &mut cache, &mut images),
                    Phase::Combat(_) => {
                        views::combat_view(main, &ctx, &mut cache, &mut images, &mut targets)
                    }
                    Phase::Shop(_) => views::shop_view(main, &ctx),
                    Phase::LevelUp(r) => {
                        views::message_view(main, &ctx, "Level up!", &r.lines.join("\n\n"))
                    }
                    Phase::Victory => views::victory_view(main, &ctx, &mut cache, &mut images),
                    Phase::GameOver => views::art_message_view(
                        main,
                        &ctx,
                        &mut cache,
                        &mut images,
                        Sprite::Ending(3),
                        "The crew has fallen",
                        GAME_OVER,
                    ),
                    Phase::Ended(e) => match e {
                        gloam_core::game::Ending::Severed => views::art_message_view(
                            main,
                            &ctx,
                            &mut cache,
                            &mut images,
                            Sprite::Ending(1),
                            "The Tap is severed",
                            SEVERED,
                        ),
                        gloam_core::game::Ending::Claimed => views::art_message_view(
                            main,
                            &ctx,
                            &mut cache,
                            &mut images,
                            Sprite::Ending(2),
                            "The Heartwell is claimed",
                            CLAIMED,
                        ),
                    },
                }
            });
            // Side panel
            body.spawn((
                Node {
                    width: px(SIDE_W),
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
                party_panel(side, &ctx, &mut cache, &mut images, &mut targets);
                match &g.phase {
                    Phase::Exploring => explore_actions(side, &ctx),
                    Phase::Combat(_) => views::combat_actions(side, &ctx),
                    Phase::Shop(_) => views::shop_sell(side, &ctx),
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
            });
        });
        if ctx.ui.modal != Modal::None {
            views::modal(root, &ctx, &mut cache, &mut images);
        }
    });
    if !settings.reduce_motion {
        spawn_fx(&mut commands, &fonts, &fx, &targets);
    }
}

fn top_bar(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let g = ctx.g;
    p.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(8), px(3)),
            border: UiRect::bottom(px(1)),
            ..row()
        },
        BackgroundColor(PANEL),
        BorderColor::all(DIM),
    ))
    .with_children(|r| {
        r.spawn(row()).with_children(|l| {
            l.spawn(head(ctx.f, format!("Depth {}", g.dungeon.depth), HEAD, INK));
            l.spawn(text(
                ctx.f,
                format!(
                    "  Scrip {}   Explored {}   Kills {}",
                    g.scrip,
                    g.dungeon.tiles.len(),
                    g.stats.kills
                ),
                BODY,
                SHADE,
            ));
            if g.dungeon.boss_defeated {
                l.spawn(text(ctx.f, "   Boss slain", BODY, GLOW));
            }
        });
        r.spawn(row()).with_children(|b| {
            icon_button(b, ctx.f, "Bag", UiAct::Modal(Modal::Inventory), true);
            icon_button(b, ctx.f, "Log", UiAct::Modal(Modal::Log), true);
            icon_button(b, ctx.f, "Menu", UiAct::Modal(Modal::Pause), true);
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

fn map_view(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let g = ctx.g;
    let here = g.pos;
    p.spawn((
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BG),
    ))
    .with_children(|area| {
        // Zero-size anchor at the centre; tiles are offset from the party's tile.
        area.spawn(Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(0),
            height: px(0),
            ..default()
        })
        .with_children(|anchor| {
            for (pos, tile) in &g.dungeon.tiles {
                let dx = (pos.x - here.x) as f32 * T;
                let dy = (pos.y - here.y) as f32 * T;
                if dx.abs() > T * 6.0 || dy.abs() > T * 4.0 {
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
                // Adjacent connected tiles are tappable to move there.
                let step = Dir::ALL.into_iter().find(|d| {
                    here.step(*d) == *pos
                        && g.dungeon
                            .tile(here)
                            .is_some_and(|h| h.exit(*d) == Exit::Open)
                });
                let mut e = anchor.spawn((
                    node,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(dx - T / 2.0),
                        top: px(dy - T / 2.0),
                        width: px(T),
                        height: px(T),
                        ..default()
                    },
                ));
                if let Some(d) = step {
                    e.insert((bevy::ui_widgets::Button, UiAct::Game(Action::Move(d))));
                }
                if let Some(icon) = encounter_icon(g, *pos, &tile.encounter) {
                    let ic = cache.get(images, Sprite::Icon(icon));
                    anchor.spawn((
                        ImageNode::new(ic).with_color(if icon == "boss" || icon == "skull" {
                            ACCENT_HI
                        } else {
                            INK
                        }),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(dx + T / 2.0 - 26.0),
                            top: px(dy - T / 2.0 + 4.0),
                            width: px(22),
                            height: px(22),
                            ..default()
                        },
                    ));
                }
                // Doors to the unknown.
                for d in Dir::ALL {
                    if let Exit::Door { locked } = tile.exit(d) {
                        let (ox, oy) = d.delta();
                        let cx = dx + ox as f32 * T / 2.0;
                        let cy = dy + oy as f32 * T / 2.0;
                        let ic = cache.get(images, Sprite::Door(locked));
                        let mut e = anchor.spawn((
                            ImageNode::new(ic),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(cx - 13.0),
                                top: px(cy - 13.0),
                                width: px(26),
                                height: px(26),
                                ..default()
                            },
                        ));
                        if *pos == here && !locked {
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
            anchor.spawn((
                ImageNode::new(img),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-20),
                    top: px(-22),
                    width: px(40),
                    height: px(40),
                    ..default()
                },
            ));
        });
    });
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
                    width: px(38),
                    height: px(38),
                    ..default()
                },
            ));
            card.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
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
                        HEAD - 2.0,
                        if h.alive { INK } else { DIM },
                    ));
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
                });
                if h.alive {
                    hp_bar(c, ctx.f, h.hp, h.max_hp, 150.0);
                    let a = &h.abilities;
                    let luck = if h.luck_armed {
                        format!("Luck {} (armed)", h.luck)
                    } else {
                        format!("Luck {}", h.luck)
                    };
                    c.spawn(text(
                        ctx.f,
                        format!(
                            "BRN{:+} REF{:+} FOC{:+} GRT{:+}  {luck}",
                            a.brawn, a.reflex, a.focus, a.grit
                        ),
                        SMALL - 1.0,
                        SHADE,
                    ));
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
        p.spawn(text(
            ctx.f,
            format!("Allies: {}", allies.join(", ")),
            SMALL,
            INK,
        ));
    }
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

    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(4), flex_grow: 1.0, overflow: Overflow::scroll_y(), ..default() }, bevy::ui_widgets::ScrollArea))
        .with_children(|list| {
            // Interactions in this tile.
            if let Some(kind) = g.interaction_here() {
                let name = match kind {
                    gloam_core::game::SceneKind::Contact(id) => gloam_core::scenario::get(gloam_core::scenario::Kind::Contact, id).name.to_string(),
                    gloam_core::game::SceneKind::Site(id) => gloam_core::scenario::get(gloam_core::scenario::Kind::Site, id).name.to_string(),
                    _ => "Treasure".into(),
                };
                button(list, f, format!("Interact: {name}"), None, UiAct::Game(Action::Interact), BtnKind::Primary, true);
            }
            if let Some(items) = g.floor.get(&g.pos).filter(|i| !i.is_empty()) {
                button(list, f, format!("Search the floor ({})", items.len()), None, UiAct::Game(Action::Search), BtnKind::Normal, true);
            }
            // Locked doors.
            let has = |k: fn(&ItemKind) -> bool| g.find_item(|i| k(&i.kind)).is_some();
            for d in Dir::ALL {
                if tile.exit(d) != (Exit::Door { locked: true }) {
                    continue;
                }
                list.spawn(text(f, format!("Locked door ({}):", d.name()), SMALL, SHADE));
                list.spawn(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(4), ..row() }).with_children(|r| {
                    if has(|k| *k == ItemKind::AccessChit) {
                        button(r, f, "Access chit", Some("50% burns out"), UiAct::Game(Action::Unlock(d, UnlockMethod::Chit)), BtnKind::Normal, true);
                    }
                    if has(|k| *k == ItemKind::OverrideKey) {
                        button(r, f, "Override key", None, UiAct::Game(Action::Unlock(d, UnlockMethod::Override)), BtnKind::Normal, true);
                    }
                    if has(|k| *k == ItemKind::BypassRig) {
                        button(r, f, "Bypass rig", Some("FOC DR10"), UiAct::Game(Action::Unlock(d, UnlockMethod::Bypass)), BtnKind::Normal, true);
                    }
                    button(r, f, "Force", Some("BRN DR14, fail: d2 dmg"), UiAct::Game(Action::Unlock(d, UnlockMethod::Force)), BtnKind::Danger, true);
                });
            }
            // Peeking.
            let methods: Vec<(PeekMethod, &str)> = [(PeekMethod::Scout, "drone scouts"), (PeekMethod::Lens, "lumen lens"), (PeekMethod::Probe, "scout drone")]
                .into_iter()
                .filter(|(m, _)| g.can_peek(*m))
                .collect();
            if let Some((m, label)) = methods.first() {
                for d in Dir::ALL {
                    if matches!(tile.exit(d), Exit::Door { .. }) && g.dungeon.tile(g.pos.step(d)).is_none() {
                        button(list, f, format!("Peek {} ({label})", d.name()), Some("See what waits before entering"), UiAct::Game(Action::Peek(d, *m)), BtnKind::Quiet, true);
                    }
                }
            }
            // Breaching tool.
            let pick = g.find_item(|i| matches!(&i.kind, ItemKind::Weapon(w) if matches!(w.special, Some(WeaponSpecial::BreachCharge { charges }) if charges > 0)));
            if pick.is_some() {
                for d in Dir::ALL {
                    if tile.exit(d) == Exit::Wall && !(g.pos == gloam_core::dungeon::ENTRANCE && d == Dir::S) {
                        button(list, f, format!("Breach {} wall", d.name()), None, UiAct::Game(Action::BreakWall(d)), BtnKind::Quiet, true);
                    }
                }
            }
            // Lantern Ward chip.
            for (h, hero) in g.heroes.iter().enumerate().filter(|(_, h)| h.alive) {
                for (i, s) in hero.chips.iter().enumerate() {
                    if let ItemKind::Chip(sc) = &s.kind
                        && sc.sigil == Sigil::LanternWard && !g.flags.lumen_ward {
                            button(list, f, format!("{}: run Lantern Ward", hero.name), Some(&format!("FOC DR{}: ward against the next monsters", sc.dr())), UiAct::Game(Action::CastLight { hero: h, chip: i }), BtnKind::Quiet, true);
                        }
                }
            }
            if g.flags.lumen_ward {
                list.spawn(text(f, "A wall of light shields you.", SMALL, GLOW));
            }
            if g.flags.cloak_tiles > 0 {
                list.spawn(text(f, format!("Ghostcloak: unnoticed for {} more chambers.", g.flags.cloak_tiles), SMALL, GLOW));
            }
            if g.dungeon.boss_defeated {
                button(list, f, "Descend deeper", Some(&format!("Depth {} - monsters grow tougher", g.dungeon.depth + 1)), UiAct::Game(Action::Descend), BtnKind::Primary, true);
            }
        });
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

#[derive(Component)]
pub struct Shake {
    t: f32,
}

fn spawn_fx(commands: &mut Commands, fonts: &Fonts, fx: &[Event], targets: &FxTargets) {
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
        if matches!(e, Event::HeroHurt { .. } | Event::EnemyHurt { .. }) {
            commands.entity(target).insert(Shake { t: -delay });
        }
    }
}

pub fn animate_fx(
    time: Res<Time>,
    mut commands: Commands,
    mut floaters: Query<(Entity, &mut Floater, &mut Node, &mut TextColor), Without<Shake>>,
    mut shakes: Query<(Entity, &mut Shake, &mut UiTransform)>,
) {
    let dt = time.delta_secs();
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
