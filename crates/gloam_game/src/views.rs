//! Phase-specific views: combat, scenes, shops, messages, and modal dialogs.

use crate::gfx::{Sprite, SpriteCache, enemy_sprite, item_icon};
use crate::menu;
use crate::play::{Ctx, FxTargets, hp_bar, log_strip, tone_color, visible_log};
use crate::theme::*;
use crate::ui::*;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use gloam_core::bestiary::{self, Special};
use gloam_core::combat::{CombatAction, CombatResult, EnemySource, Turn};
use gloam_core::game::{Action, InvSlot, Phase, SceneKind, ShopKind, Trophy};
use gloam_core::items::{Item, ItemKind, SigilUse, Slot};

fn scroll_col() -> (Node, ScrollArea) {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            flex_grow: 1.0,
            flex_basis: px(0),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
    )
}

// ---- Combat ------------------------------------------------------------------------------------

pub fn combat_view(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    targets: &mut FxTargets,
) {
    let Phase::Combat(c) = &ctx.g.phase else {
        return;
    };
    let f = ctx.f;
    p.spawn(Node {
        padding: UiRect::axes(px(10), px(4)),
        justify_content: JustifyContent::SpaceBetween,
        ..row()
    })
    .with_children(|r| {
        r.spawn(head(
            f,
            format!("Combat - round {}", c.round),
            HEAD,
            ACCENT_HI,
        ));
        r.spawn(text(
            f,
            if c.players_first {
                "You won initiative"
            } else {
                "They struck first"
            },
            SMALL,
            SHADE,
        ));
    });
    let bd = cache.get(
        images,
        Sprite::Backdrop((ctx.g.dungeon.depth.clamp(1, 5) - 1) as u8),
    );
    p.spawn((
        ImageNode::new(bd),
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_content: AlignContent::Center,
            column_gap: px(8),
            row_gap: px(8),
            padding: UiRect::all(px(6)),
            overflow: Overflow::clip(),
            ..row()
        },
    ))
    .with_children(|grid| {
        let many = c.enemies.iter().filter(|e| e.alive()).count() > 6;
        for (i, e) in c.enemies.iter().enumerate() {
            let dead = !e.alive();
            if dead && !ctx.ui.fx.is_empty() {
                // (fx already consumed this frame; dead foes are shown faded below)
            }
            let boss = e.is_boss();
            let size: f32 = if boss {
                112.0
            } else if many {
                48.0
            } else {
                64.0
            };
            let selected = i == ctx.ui.target && !dead && c.result.is_none();
            let mut card = grid.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(4)),
                    border: UiRect::all(px(if selected { 2.0 } else { 1.0 })),
                    width: px(size + 56.0),
                    ..default()
                },
                BackgroundColor(if dead { BG } else { PANEL }),
                BorderColor::all(if selected { GLOW } else { DIM }),
                UiTransform::default(),
            ));
            if !dead {
                card.insert((bevy::ui_widgets::Button, UiAct::Target(i)));
            }
            targets.enemies.insert(e.uid, card.id());
            card.with_children(|cc| {
                let img = cache.get(images, enemy_sprite(e));
                cc.spawn((
                    ImageNode::new(img).with_color(if dead {
                        DIM.with_alpha(0.5)
                    } else {
                        Color::WHITE
                    }),
                    Node {
                        width: px(size),
                        height: px(size),
                        ..default()
                    },
                ));
                cc.spawn(text(
                    f,
                    &e.name,
                    SMALL + 1.0,
                    if dead {
                        DIM
                    } else if boss {
                        ACCENT_HI
                    } else {
                        INK
                    },
                ));
                if dead {
                    cc.spawn(text(f, "slain", SMALL, DIM));
                } else {
                    hp_bar(cc, f, e.hp, e.max_hp, size.min(70.0));
                    let armor = e
                        .armor
                        .map(|a| format!("Armor {a}"))
                        .unwrap_or_else(|| "No armor".into());
                    cc.spawn(text(
                        f,
                        format!("{armor} | Hit DR{}", e.hit_dr()),
                        SMALL - 1.0,
                        SHADE,
                    ));
                    cc.spawn(text(
                        f,
                        format!("{} {}", e.attack, e.damage),
                        SMALL - 1.0,
                        SHADE,
                    ));
                    if selected && let Some(s) = special_text(e) {
                        cc.spawn((
                            text(f, s, SMALL - 1.0, ACCENT_HI),
                            Node {
                                max_width: px(size + 50.0),
                                ..default()
                            },
                        ));
                    }
                }
            });
        }
    });
    if let Some(r) = c.result {
        let (title, color) = match r {
            CombatResult::Victory => ("VICTORY", GLOW),
            CombatResult::Escaped => ("YOU ESCAPED", INK),
            CombatResult::Defeat => ("DEFEAT", ACCENT_HI),
        };
        p.spawn(Node {
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(4)),
            ..row()
        })
        .with_child(banner(f, title, TITLE + 6.0, color));
    }
    log_strip(p, ctx, 6);
}

fn special_text(e: &gloam_core::combat::Enemy) -> Option<&'static str> {
    match e.source {
        EnemySource::Monster(id) => bestiary::monster(id)
            .map(|m| m.special_text)
            .filter(|t| *t != "—"),
        EnemySource::Boss(id) => bestiary::boss(id).map(|b| b.special_text),
        _ => None,
    }
}

pub fn combat_actions(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let Phase::Combat(c) = &ctx.g.phase else {
        return;
    };
    let f = ctx.f;
    if c.result.is_some() {
        button(
            p,
            f,
            "Continue",
            None,
            UiAct::Game(Action::Combat(CombatAction::Continue)),
            BtnKind::Primary,
            true,
        );
        return;
    }
    let Turn::Hero(h) = c.turn else { return };
    let hero = &ctx.g.heroes[h];
    let target = c
        .enemies
        .get(ctx.ui.target)
        .filter(|e| e.alive())
        .or_else(|| c.first_living().map(|i| &c.enemies[i]));
    let tname = target.map(|e| e.name.clone()).unwrap_or_default();
    let dr = target.map(|e| e.hit_dr()).unwrap_or(12);
    p.spawn(head(f, format!("{}'s turn", hero.name), HEAD, GLOW));
    p.spawn(text(f, format!("Target: {tname}"), SMALL, SHADE));
    p.spawn(scroll_col()).with_children(|list| {
        let restrained = hero.has(gloam_core::hero::Condition::Entangled);
        for (i, it) in hero.weapons.iter().enumerate() {
            let ItemKind::Weapon(w) = &it.kind else {
                continue;
            };
            let ab = w.attack_ability();
            let m = hero.ability(ab) + w.hit_bonus as i32;
            let hint = format!(
                "{} {:+} vs DR{dr}, dmg {}{}",
                ab.short(),
                m,
                w.damage,
                if hero.damage_bonus() > 0 { "+1" } else { "" }
            );
            let verb = if w.reach == gloam_core::items::Reach::Melee {
                "Strike"
            } else {
                "Shoot"
            };
            button(
                list,
                f,
                format!("{verb}: {}", w.name),
                Some(&hint),
                UiAct::Game(Action::Combat(CombatAction::Attack {
                    weapon: i,
                    target: ctx.ui.target,
                    mighty: ctx.ui.mighty,
                })),
                BtnKind::Primary,
                !restrained,
            );
        }
        if hero.weapons.is_empty() {
            list.spawn(text(
                f,
                "No weapon! Run a chip, use an item, or flee.",
                SMALL,
                ACCENT_HI,
            ));
        }
        list.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(4),
            ..row()
        })
        .with_children(|r| {
            button_sel(
                r,
                f,
                "Mighty blow",
                Some("1 Luck: max damage"),
                UiAct::ToggleMighty,
                BtnKind::Quiet,
                hero.luck > 0,
                ctx.ui.mighty,
            );
            button_sel(
                r,
                f,
                if hero.luck_armed {
                    "Luck armed"
                } else {
                    "Arm Luck"
                },
                Some("Reroll next failure"),
                UiAct::Game(Action::Combat(CombatAction::ToggleLuck)),
                BtnKind::Quiet,
                hero.luck > 0,
                hero.luck_armed,
            );
        });
        let mute = hero.has(gloam_core::hero::Condition::Jammed);
        for (i, it) in hero.chips.iter().enumerate() {
            let ItemKind::Chip(s) = &it.kind else {
                continue;
            };
            if s.sigil.usage() != SigilUse::Combat {
                continue;
            }
            let hint = format!(
                "FOC {:+} vs DR{}; fail: {} dmg & crumbles",
                hero.ability(gloam_core::stats::Ability::Focus),
                s.dr(),
                s.backlash()
            );
            button(
                list,
                f,
                format!("Run {}", s.sigil.name()),
                Some(&hint),
                UiAct::Game(Action::Combat(CombatAction::Cast {
                    chip: i,
                    target: ctx.ui.target,
                })),
                BtnKind::Normal,
                !mute,
            );
        }
        for (i, it) in hero.pack.iter().enumerate() {
            if matches!(
                it.kind,
                ItemKind::Potion(_) | ItemKind::NutrientBrick | ItemKind::FocusTab { .. }
            ) {
                button(
                    list,
                    f,
                    format!("Use {}", it.name()),
                    Some(&it.summary()),
                    UiAct::Game(Action::Combat(CombatAction::UseItem { item: i })),
                    BtnKind::Normal,
                    true,
                );
            }
        }
        if target.is_some_and(|e| e.special == Special::Negotiable) {
            button(
                list,
                f,
                "Parley",
                Some("FOC vs DR12: it leaves peacefully"),
                UiAct::Game(Action::Combat(CombatAction::Parley {
                    target: ctx.ui.target,
                })),
                BtnKind::Normal,
                true,
            );
        }
        button(
            list,
            f,
            "Escape",
            Some("Each hero REF DR12; failures take a hit"),
            UiAct::Game(Action::Combat(CombatAction::Escape)),
            BtnKind::Danger,
            true,
        );
    });
}

// ---- Scenes --------------------------------------------------------------------------------------

pub fn scene_view(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let g = ctx.g;
    let Some(scene) = g.scene() else { return };
    let f = ctx.f;
    let (title, desc) = g.scene_text();
    let (sprite, info) = match scene.kind {
        SceneKind::Contact(id) => {
            let sc = gloam_core::scenario::get(gloam_core::scenario::Kind::Contact, id);
            (Sprite::Contact(id), sc.effect.to_string())
        }
        SceneKind::Site(id) => (
            Sprite::Site(id),
            gloam_core::scenario::get(gloam_core::scenario::Kind::Site, id)
                .effect
                .to_string(),
        ),
        SceneKind::Treasure => (Sprite::Icon("chest"), String::new()),
        SceneKind::Loot => (Sprite::Icon("bag"), String::new()),
    };
    p.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        padding: UiRect::all(px(10)),
        column_gap: px(12),
        align_items: AlignItems::FlexStart,
        ..row()
    })
    .with_children(|r| {
        let img = cache.get(images, sprite);
        r.spawn((
            ImageNode::new(img),
            Node {
                width: px(128),
                height: px(128),
                ..default()
            },
            BackgroundColor(PANEL),
        ));
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            flex_grow: 1.0,
            flex_basis: px(0),
            height: percent(100),
            ..default()
        })
        .with_children(|c| {
            c.spawn(head(f, &title, HEAD + 3.0, INK));
            c.spawn(text(f, &desc, BODY, SHADE));
            if !info.is_empty() {
                c.spawn(text(f, &info, SMALL + 1.0, GLOW));
            }
            c.spawn(scroll_col()).with_children(|list| {
                for n in scene
                    .notes
                    .iter()
                    .rev()
                    .take(6)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    list.spawn(text(f, format!("> {n}"), SMALL + 1.0, INK));
                }
                list.spawn(Node {
                    height: px(4),
                    ..default()
                });
                for (i, ch) in g.scene_choices().iter().enumerate() {
                    let kind = if ch.code == 0 {
                        BtnKind::Quiet
                    } else if ch.label.starts_with("Attack") || ch.label.starts_with("Refuse") {
                        BtnKind::Danger
                    } else {
                        BtnKind::Normal
                    };
                    let label = if ch.code == 0 {
                        ch.label.clone()
                    } else {
                        format!("{}. {}", i + 1, ch.label)
                    };
                    button(
                        list,
                        f,
                        label,
                        Some(&ch.hint),
                        UiAct::Game(Action::Choose(ch.code)),
                        kind,
                        ch.enabled,
                    );
                }
            });
        });
    });
}

// ---- Shop ----------------------------------------------------------------------------------------

pub fn shop_view(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let Phase::Shop(shop) = &ctx.g.phase else {
        return;
    };
    let f = ctx.f;
    let g = ctx.g;
    let buyer = ctx.ui.shop_hero.min(g.heroes.len().saturating_sub(1));
    let buyer = if g.heroes[buyer].alive {
        buyer
    } else {
        g.leader_index()
    };
    let title = match shop.kind {
        ShopKind::Outfitter => "The Outfitter".to_string(),
        ShopKind::Contact(id) => gloam_core::scenario::get(gloam_core::scenario::Kind::Contact, id)
            .name
            .to_string(),
        ShopKind::Site(id) => gloam_core::scenario::get(gloam_core::scenario::Kind::Site, id)
            .name
            .to_string(),
    };
    p.spawn(Node {
        padding: UiRect::axes(px(10), px(6)),
        justify_content: JustifyContent::SpaceBetween,
        ..row()
    })
    .with_children(|r| {
        r.spawn(head(f, title, HEAD + 2.0, INK));
        r.spawn(text(f, format!("Scrip: {}", g.scrip), BODY, GLOW));
    });
    p.spawn(Node {
        padding: UiRect::axes(px(10), px(0)),
        ..row()
    })
    .with_children(|r| {
        r.spawn(text(f, "Buy for:", SMALL, SHADE));
        for (i, h) in g.heroes.iter().enumerate().filter(|(_, h)| h.alive) {
            button_sel(
                r,
                f,
                &h.name,
                None,
                UiAct::ShopHero(i),
                BtnKind::Quiet,
                true,
                i == buyer,
            );
        }
    });
    p.spawn((
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(6),
            row_gap: px(6),
            padding: UiRect::all(px(10)),
            flex_grow: 1.0,
            flex_basis: px(0),
            overflow: Overflow::scroll_y(),
            ..row()
        },
        ScrollArea,
    ))
    .with_children(|grid| {
        for (i, it) in shop.stock.iter().enumerate() {
            let room = it.slot() == Slot::Armor || g.heroes[buyer].has_room(it.slot());
            let afford = g.scrip >= it.value;
            let hint = if !afford {
                "Too expensive".to_string()
            } else if !room {
                "No room".to_string()
            } else {
                it.summary()
            };
            grid.spawn(Node {
                width: px(250),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|w| {
                button(
                    w,
                    f,
                    format!("{} - {}s", it.name(), it.value),
                    Some(&hint),
                    UiAct::Game(Action::Buy {
                        index: i,
                        hero: buyer,
                    }),
                    BtnKind::Normal,
                    afford && room,
                );
            });
        }
    });
}

pub fn shop_sell(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let Phase::Shop(shop) = &ctx.g.phase else {
        return;
    };
    let f = ctx.f;
    button(
        p,
        f,
        "Leave the shop",
        None,
        UiAct::Game(Action::Continue),
        BtnKind::Primary,
        true,
    );
    if !shop.buys {
        p.spawn(text(f, "This merchant does not buy.", SMALL, SHADE));
        return;
    }
    p.spawn(text(
        f,
        format!("Sell (pays {}%):", shop.buy_rate),
        SMALL,
        SHADE,
    ));
    p.spawn(scroll_col()).with_children(|list| {
        for (h, hero) in ctx.g.heroes.iter().enumerate().filter(|(_, h)| h.alive) {
            for (slot, it) in inventory(hero) {
                let price = it.value * shop.buy_rate / 100;
                button(
                    list,
                    f,
                    format!("{}: {} +{price}s", hero.name, it.name()),
                    None,
                    UiAct::Game(Action::Sell { hero: h, slot }),
                    BtnKind::Quiet,
                    true,
                );
            }
        }
    });
}

pub fn inventory(h: &gloam_core::hero::Hero) -> Vec<(InvSlot, &Item)> {
    let mut v: Vec<(InvSlot, &Item)> = vec![];
    v.extend(h.armor.iter().map(|a| (InvSlot::Armor, a)));
    v.extend(
        h.weapons
            .iter()
            .enumerate()
            .map(|(i, it)| (InvSlot::Weapon(i), it)),
    );
    v.extend(
        h.chips
            .iter()
            .enumerate()
            .map(|(i, it)| (InvSlot::Chip(i), it)),
    );
    v.extend(
        h.implants
            .iter()
            .enumerate()
            .map(|(i, it)| (InvSlot::Implant(i), it)),
    );
    v.extend(
        h.pack
            .iter()
            .enumerate()
            .map(|(i, it)| (InvSlot::Pack(i), it)),
    );
    v
}

// ---- Messages ------------------------------------------------------------------------------------

pub fn message_view(p: &mut ChildSpawnerCommands, ctx: &Ctx, title: &str, body: &str) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::all(px(20)),
        row_gap: px(12),
        flex_grow: 1.0,
        ..default()
    })
    .with_children(|c| {
        c.spawn(banner(ctx.f, title, TITLE, GLOW));
        c.spawn((
            text(ctx.f, body, BODY, INK),
            Node {
                max_width: px(500),
                ..default()
            },
        ));
    });
}

pub fn art_message_view(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    art: Sprite,
    title: &str,
    body: &str,
) {
    let img = cache.get(images, art);
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::all(px(10)),
        row_gap: px(8),
        flex_grow: 1.0,
        overflow: Overflow::scroll_y(),
        ..default()
    })
    .insert(ScrollArea)
    .with_children(|c| {
        c.spawn((
            ImageNode::new(img),
            Node {
                width: px(480),
                height: px(270),
                min_height: px(270),
                border: UiRect::all(px(1)),
                ..default()
            },
            BorderColor::all(DIM),
        ));
        c.spawn(banner(ctx.f, title, TITLE * 0.8, GLOW));
        c.spawn((
            text(ctx.f, body, BODY, INK),
            Node {
                max_width: px(560),
                ..default()
            },
        ));
    });
}

pub fn victory_view(
    p: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let g = ctx.g;
    let boss = g
        .stats
        .bosses
        .last()
        .and_then(|b| bestiary::boss(*b))
        .map(|b| b.name)
        .unwrap_or("The boss");
    let body = format!(
        "{boss} is down. The sector falls quiet and the lift cage unlocks.\n\nSector {} cleared. Kills: {}. Scrip earned: {}.\n\nYou may keep exploring this sector - its remaining chambers still hold loot and danger - or take the lift down to a deadlier one.",
        g.dungeon.depth, g.stats.kills, g.stats.scrip_earned
    );
    art_message_view(
        p,
        ctx,
        cache,
        images,
        Sprite::Ending(0),
        "Sector boss down",
        &body,
    );
}

// ---- Modals --------------------------------------------------------------------------------------

pub fn modal(
    root: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        GlobalZIndex(10),
    ))
    .with_children(|ov| {
        ov.spawn((
            Node {
                width: percent(94),
                height: percent(92),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(10)),
                row_gap: px(6),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Stretch,
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(SHADE),
        ))
        .with_children(|m| match ctx.ui.modal {
            Modal::Inventory => inventory_modal(m, ctx, cache, images),
            Modal::Log => {
                header(m, ctx, "Chronicle");
                m.spawn(scroll_col()).with_children(|l| {
                    for line in visible_log(ctx, 400) {
                        l.spawn(text(ctx.f, &line.text, SMALL + 1.0, tone_color(line.tone)));
                    }
                });
            }
            Modal::Pause => {
                header(m, ctx, "Paused");
                m.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    width: px(320),
                    align_self: AlignSelf::Center,
                    ..default()
                })
                .with_children(|c| {
                    button(
                        c,
                        ctx.f,
                        "Resume",
                        None,
                        UiAct::Modal(Modal::None),
                        BtnKind::Primary,
                        true,
                    );
                    button(
                        c,
                        ctx.f,
                        "Settings",
                        None,
                        UiAct::Modal(Modal::Settings),
                        BtnKind::Normal,
                        true,
                    );
                    button(
                        c,
                        ctx.f,
                        "How to play",
                        None,
                        UiAct::Modal(Modal::Help),
                        BtnKind::Normal,
                        true,
                    );
                    button(
                        c,
                        ctx.f,
                        "Save & return to menu",
                        Some("Progress is saved after every action."),
                        UiAct::ToMenu,
                        BtnKind::Normal,
                        true,
                    );
                    if !cfg!(target_os = "android") {
                        button(
                            c,
                            ctx.f,
                            "Save & quit",
                            None,
                            UiAct::Quit,
                            BtnKind::Quiet,
                            true,
                        );
                    }
                });
            }
            Modal::Settings => {
                header(m, ctx, "Settings");
                m.spawn(Node {
                    align_self: AlignSelf::Center,
                    ..default()
                })
                .with_children(|c| menu::settings_panel(c, ctx.f, ctx.settings));
            }
            Modal::Help => {
                header(m, ctx, "How to play");
                menu::help_panel(m, ctx.f, ctx.ui.help_page);
            }
            Modal::None => {}
        });
    });
}

fn header(p: &mut ChildSpawnerCommands, ctx: &Ctx, title: &str) {
    p.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        ..row()
    })
    .with_children(|r| {
        r.spawn(head(ctx.f, title, HEAD + 3.0, INK));
        icon_button(r, ctx.f, "Close", UiAct::Modal(Modal::None), true);
    });
}

fn inventory_modal(
    m: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let g = ctx.g;
    let f = ctx.f;
    let hi = ctx.ui.inv_hero.min(g.heroes.len().saturating_sub(1));
    let hero = &g.heroes[hi];
    let in_combat = matches!(g.phase, Phase::Combat(_));
    let can_manage = !in_combat && hero.alive;
    m.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        ..row()
    })
    .with_children(|r| {
        r.spawn(row()).with_children(|tabs| {
            for (i, h) in g.heroes.iter().enumerate() {
                button_sel(
                    tabs,
                    f,
                    &h.name,
                    None,
                    UiAct::InvHero(i),
                    BtnKind::Quiet,
                    true,
                    i == hi,
                );
            }
        });
        icon_button(r, f, "Close", UiAct::Modal(Modal::None), true);
    });
    m.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        column_gap: px(10),
        align_items: AlignItems::Stretch,
        ..row()
    })
    .with_children(|body| {
        // Left: character sheet
        body.spawn(Node {
            flex_direction: FlexDirection::Column,
            width: px(270),
            row_gap: px(3),
            ..default()
        })
        .with_children(|c| {
            c.spawn(row()).with_children(|r| {
                let img = cache.get(
                    images,
                    Sprite::Hero(hero.appearance.seed, hero.archetype as u8),
                );
                r.spawn((
                    ImageNode::new(img),
                    Node {
                        width: px(56),
                        height: px(56),
                        ..default()
                    },
                ));
                r.spawn(col()).with_children(|cc| {
                    cc.spawn(head(f, &hero.name, HEAD + 1.0, INK));
                    cc.spawn(text(
                        f,
                        format!("Level {}  Kills {}", hero.level, hero.kills),
                        SMALL,
                        SHADE,
                    ));
                    cc.spawn(text(
                        f,
                        format!("HP {}/{}  Luck {}", hero.hp, hero.max_hp, hero.luck),
                        BODY,
                        INK,
                    ));
                });
            });
            for a in gloam_core::stats::Ability::ALL {
                let base = hero.abilities.get(a);
                let eff = hero.ability(a);
                let extra = if eff != base as i32 {
                    format!(" (now {eff:+})")
                } else {
                    String::new()
                };
                c.spawn(text(
                    f,
                    format!("{} {:+}{extra}", a.name(), base),
                    BODY,
                    INK,
                ));
                c.spawn(text(f, format!("  {}", a.usage()), SMALL - 1.0, DIM));
            }
            for cond in &hero.conditions {
                c.spawn(text(
                    f,
                    format!("{}: {}", cond.name(), cond.description()),
                    SMALL,
                    ACCENT_HI,
                ));
            }
            let trophies = g.trophies.len();
            if trophies > 0 {
                let names: Vec<String> = g
                    .trophies
                    .iter()
                    .take(8)
                    .map(|t| match t {
                        Trophy::Monster(id) => bestiary::monster(*id)
                            .map(|m| m.name.to_string())
                            .unwrap_or_default(),
                        Trophy::Contact(id) => format!(
                            "token of {}",
                            gloam_core::scenario::get(gloam_core::scenario::Kind::Contact, *id)
                                .name
                        ),
                    })
                    .collect();
                c.spawn(text(
                    f,
                    format!("Party trophies ({trophies}): {}", names.join(", ")),
                    SMALL - 1.0,
                    SHADE,
                ));
            }
        });
        // Middle: items
        body.spawn(scroll_col()).with_children(|list| {
            let items = inventory(hero);
            if items.is_empty() {
                list.spawn(text(f, "Empty-handed.", BODY, DIM));
            }
            list.spawn(text(
                f,
                format!(
                    "Weapons {}/2  Chips {}/3  Implants {}/2  Pack {}/8",
                    hero.weapons.len(),
                    hero.chips.len(),
                    hero.implants.len(),
                    hero.pack.len()
                ),
                SMALL,
                SHADE,
            ));
            for (slot, it) in items {
                let sel = ctx.ui.inv_sel == Some(slot);
                list.spawn(row()).with_children(|r| {
                    let ic = cache.get(images, Sprite::Icon(item_icon(it)));
                    r.spawn((
                        ImageNode::new(ic),
                        Node {
                            width: px(24),
                            height: px(24),
                            ..default()
                        },
                    ));
                    r.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|w| {
                        let tag = if slot == InvSlot::Armor {
                            " (worn)"
                        } else {
                            ""
                        };
                        button_sel(
                            w,
                            f,
                            format!("{}{tag}", it.name()),
                            Some(&it.summary()),
                            UiAct::InvSelect(if sel { None } else { Some(slot) }),
                            BtnKind::Quiet,
                            true,
                            sel,
                        );
                    });
                });
            }
        });
        // Right: actions for the selected item
        body.spawn(Node {
            flex_direction: FlexDirection::Column,
            width: px(200),
            row_gap: px(5),
            ..default()
        })
        .with_children(|a| {
            let Some(slot) = ctx.ui.inv_sel else {
                a.spawn(text(
                    f,
                    if in_combat {
                        "Items are used from the combat panel during a fight."
                    } else {
                        "Select an item to use, give or drop it."
                    },
                    SMALL,
                    SHADE,
                ));
                return;
            };
            let Some(item) = g.item_at(hi, slot) else {
                return;
            };
            a.spawn(head(f, item.name(), HEAD - 1.0, INK));
            if let InvSlot::Pack(i) = slot {
                let usable = matches!(
                    item.kind,
                    ItemKind::Potion(_)
                        | ItemKind::NutrientBrick
                        | ItemKind::FocusTab { .. }
                        | ItemKind::Ghostcloak
                );
                if usable {
                    button(
                        a,
                        f,
                        "Use",
                        None,
                        UiAct::Game(Action::UseItem { hero: hi, item: i }),
                        BtnKind::Primary,
                        can_manage,
                    );
                }
            }
            if let (InvSlot::Chip(i), ItemKind::Chip(s)) = (slot, &item.kind)
                && s.sigil == gloam_core::items::Sigil::LanternWard
            {
                button(
                    a,
                    f,
                    "Run now",
                    Some("Ward against monsters"),
                    UiAct::Game(Action::CastLight { hero: hi, chip: i }),
                    BtnKind::Primary,
                    can_manage && matches!(g.phase, Phase::Exploring),
                );
            }
            for (j, other) in g.heroes.iter().enumerate() {
                if j != hi && other.alive {
                    button(
                        a,
                        f,
                        format!("Give to {}", other.name),
                        None,
                        UiAct::Game(Action::Give {
                            hero: hi,
                            slot,
                            to: j,
                        }),
                        BtnKind::Normal,
                        can_manage,
                    );
                }
            }
            button(
                a,
                f,
                "Drop",
                Some("Left on this tile's floor"),
                UiAct::Game(Action::Drop { hero: hi, slot }),
                BtnKind::Danger,
                can_manage,
            );
        });
    });
}
