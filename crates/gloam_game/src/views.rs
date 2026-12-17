//! Phase-specific views: combat, scenes, shops, messages, and modal dialogs.

use crate::gfx::{Sprite, SpriteCache, enemy_sprite, item_icon};
use crate::menu;
use crate::play::{Ctx, FxTargets, hp_bar, log_strip, tone_color, visible_log};
use crate::theme::*;
use crate::ui::*;
use crate::widgets::*;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use gloam_core::bestiary::{self, Special};
use gloam_core::combat::{CombatAction, CombatResult, EnemySource, Turn};
use gloam_core::game::{Action, InvSlot, Phase, SceneKind, ShopKind, Trophy};
use gloam_core::items::{Item, ItemKind, SigilUse, Slot};
use gloam_core::rng::Dice;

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
            min_height: px(0),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_content: if ctx.lay.compact {
                AlignContent::FlexStart
            } else {
                AlignContent::Center
            },
            column_gap: px(8),
            row_gap: px(8),
            padding: UiRect::all(px(6)),
            // A big boss card + its text can be taller than the arena (short screens): it scrolls.
            overflow: Overflow::scroll_y(),
            ..row()
        },
        bevy::ui_widgets::ScrollArea,
    ))
    .with_children(|grid| {
        let many = c.enemies.iter().filter(|e| e.alive()).count() > 6;
        for (i, e) in c.enemies.iter().enumerate() {
            let dead = !e.alive();
            if dead && !ctx.ui.fx.is_empty() {
                // (fx already consumed this frame; dead foes are shown faded below)
            }
            let boss = e.is_boss();
            let phone = ctx.lay.phone();
            let compact = ctx.lay.compact;
            let size: f32 = if boss {
                if phone {
                    120.0
                } else if compact {
                    80.0
                } else {
                    112.0
                }
            } else if many {
                if phone { 56.0 } else { 48.0 }
            } else if phone {
                80.0
            } else if compact {
                52.0
            } else {
                64.0
            };
            let selected = i == ctx.ui.target && !dead && c.result.is_none();
            let mut card = grid.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(4)),
                    border: UiRect::all(px(if selected { 3.0 } else { 1.0 })),
                    width: if phone {
                        if boss || c.enemies.len() == 1 {
                            percent(70)
                        } else if many {
                            percent(31)
                        } else {
                            percent(47)
                        }
                    } else {
                        px(size + 56.0)
                    },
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
                    if phone {
                        crate::play::hp_bar_fluid(cc, f, e.hp, e.max_hp);
                    } else {
                        hp_bar(cc, f, e.hp, e.max_hp, size.min(70.0));
                    }
                    let brief = ctx.lay.compact && !selected;
                    let armor = e
                        .armor
                        .map(|a| format!("Armor {a}"))
                        .unwrap_or_else(|| "No armor".into());
                    if !brief {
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
                    }
                    if selected {
                        tag(cc, f, "TARGET", GLOW);
                    }
                    if selected && let Some(s) = special_text(e) {
                        cc.spawn((
                            text(f, s, SMALL - 1.0, ACCENT_HI),
                            Node {
                                max_width: if phone { percent(100) } else { px(size + 50.0) },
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
    log_strip(
        p,
        ctx,
        if ctx.lay.phone() {
            3
        } else if ctx.lay.compact {
            2
        } else {
            6
        },
    );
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
    let phone = ctx.lay.phone() || ctx.lay.compact;
    let target = c
        .enemies
        .get(ctx.ui.target)
        .filter(|e| e.alive())
        .or_else(|| c.first_living().map(|i| &c.enemies[i]));
    let tname = target.map(|e| e.name.clone()).unwrap_or_default();
    let dr = target.map(|e| e.hit_dr()).unwrap_or(12);
    let restrained = hero.has(gloam_core::hero::Condition::Entangled);
    let mute = hero.has(gloam_core::hero::Condition::Jammed);
    let combat_chips: Vec<(usize, &gloam_core::items::Chip)> = hero
        .chips
        .iter()
        .enumerate()
        .filter_map(|(i, it)| match &it.kind {
            ItemKind::Chip(s) if s.sigil.usage() == SigilUse::Combat => Some((i, s)),
            _ => None,
        })
        .collect();
    let usable: Vec<(usize, &Item)> = hero
        .pack
        .iter()
        .enumerate()
        .filter(|(_, it)| {
            matches!(
                it.kind,
                ItemKind::Potion(_) | ItemKind::NutrientBrick | ItemKind::FocusTab { .. }
            )
        })
        .collect();
    // On phones the three groups are tabs, so ordinary attacks are one tap from the default view.
    let tab = if phone {
        ctx.ui.combat_tab
    } else {
        CombatTab::Attack
    };
    let tab = match tab {
        CombatTab::Sigils if combat_chips.is_empty() => CombatTab::Attack,
        CombatTab::Items if usable.is_empty() => CombatTab::Attack,
        t => t,
    };
    if ctx.lay.compact {
        // Landscape phone: one tight line, the target name truncates rather than wrapping.
        p.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(6),
            flex_shrink: 0.0,
            ..row()
        })
        .with_children(|r| {
            r.spawn(head(f, format!("{}'s turn", hero.name), HEAD - 3.0, GLOW));
            r.spawn((
                text(f, format!("Target: {tname}"), SMALL - 1.0, INK),
                Node {
                    flex_shrink: 1.0,
                    min_width: px(0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ));
        });
    } else {
        p.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            flex_wrap: FlexWrap::Wrap,
            ..row()
        })
        .with_children(|r| {
            r.spawn(head(f, format!("{}'s turn", hero.name), HEAD, GLOW));
            r.spawn(text(f, format!("Target: {tname}"), SMALL, INK));
        });
    }
    if phone {
        segmented(
            p,
            f,
            vec![
                (
                    "Attack".into(),
                    UiAct::CombatTab(CombatTab::Attack),
                    tab == CombatTab::Attack,
                ),
                (
                    format!("Sigils {}", combat_chips.len()),
                    UiAct::CombatTab(CombatTab::Sigils),
                    tab == CombatTab::Sigils,
                ),
                (
                    format!("Items {}", usable.len()),
                    UiAct::CombatTab(CombatTab::Items),
                    tab == CombatTab::Items,
                ),
                (
                    "Escape".into(),
                    UiAct::Game(Action::Combat(CombatAction::Escape)),
                    false,
                ),
            ],
        );
    }
    let list_node = if ctx.lay.compact && !ctx.lay.phone() {
        // Landscape phone: the list fills whatever the side panel has left and scrolls.
        (
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            bevy::ui_widgets::ScrollArea,
        )
    } else if phone {
        (
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                max_height: px((ctx.lay.h * if ctx.lay.compact { 0.32 } else { 0.26 }).max(100.0)),
                overflow: Overflow::scroll_y(),
                flex_shrink: 1.0,
                ..default()
            },
            bevy::ui_widgets::ScrollArea,
        )
    } else {
        scroll_col()
    };
    p.spawn(list_node).with_children(|list| {
        if tab == CombatTab::Attack {
            let wrap = |list: &mut ChildSpawnerCommands| {
                list.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(6),
                    row_gap: px(6),
                    ..row()
                })
                .id()
            };
            let grid = if phone { Some(wrap(list)) } else { None };
            let attack_buttons = |list: &mut ChildSpawnerCommands| {
                for (i, it) in hero.weapons.iter().enumerate() {
                    let ItemKind::Weapon(w) = &it.kind else {
                        continue;
                    };
                    let ab = w.attack_ability();
                    let m = hero.ability(ab) + w.hit_bonus as i32;
                    let hint = if restrained {
                        "Entangled: cannot attack".to_string()
                    } else {
                        format!(
                            "{} {:+} vs DR{dr}, dmg {}{}",
                            ab.short(),
                            m,
                            w.damage,
                            if hero.damage_bonus() > 0 { "+1" } else { "" }
                        )
                    };
                    let verb = if w.reach == gloam_core::items::Reach::Melee {
                        "Strike"
                    } else {
                        "Shoot"
                    };
                    let act = UiAct::Game(Action::Combat(CombatAction::Attack {
                        weapon: i,
                        target: ctx.ui.target,
                        mighty: ctx.ui.mighty,
                    }));
                    let label = format!("{verb}: {}", w.name);
                    if phone {
                        list.spawn(Node {
                            width: if hero.weapons.len() > 1 {
                                percent(48.5)
                            } else {
                                percent(100)
                            },
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|w2| {
                            button(
                                w2,
                                f,
                                label,
                                Some(&hint),
                                act,
                                BtnKind::Primary,
                                !restrained,
                            );
                        });
                    } else {
                        button(
                            list,
                            f,
                            label,
                            Some(&hint),
                            act,
                            BtnKind::Primary,
                            !restrained,
                        );
                    }
                }
            };
            if let Some(g) = grid {
                list.commands().entity(g).with_children(attack_buttons);
            } else {
                attack_buttons(list);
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
                column_gap: px(4),
                ..row()
            })
            .with_children(|r| {
                button_sel(
                    r,
                    f,
                    "Mighty blow",
                    Some(if hero.luck > 0 {
                        "1 Luck: max damage"
                    } else {
                        "No Luck left"
                    }),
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
                    Some(if hero.luck > 0 {
                        "Reroll next failure"
                    } else {
                        "No Luck left"
                    }),
                    UiAct::Game(Action::Combat(CombatAction::ToggleLuck)),
                    BtnKind::Quiet,
                    hero.luck > 0,
                    hero.luck_armed,
                );
            });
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
        }
        if tab == CombatTab::Sigils || !phone {
            for (i, s) in &combat_chips {
                let hint = if mute {
                    "Jammed: sigils offline".to_string()
                } else {
                    format!(
                        "FOC {:+} vs DR{}; fail: {} dmg & crumbles",
                        hero.ability(gloam_core::stats::Ability::Focus),
                        s.dr(),
                        s.backlash()
                    )
                };
                button(
                    list,
                    f,
                    format!("Run {}", s.sigil.name()),
                    Some(&hint),
                    UiAct::Game(Action::Combat(CombatAction::Cast {
                        chip: *i,
                        target: ctx.ui.target,
                    })),
                    BtnKind::Normal,
                    !mute,
                );
            }
        }
        if tab == CombatTab::Items || !phone {
            for (i, it) in &usable {
                button(
                    list,
                    f,
                    format!("Use {}", it.name()),
                    Some(&it.summary()),
                    UiAct::Game(Action::Combat(CombatAction::UseItem { item: *i })),
                    BtnKind::Normal,
                    true,
                );
            }
        }
    });
    if !phone {
        button(
            p,
            f,
            "Escape",
            Some("Each hero REF DR12; failures take a hit"),
            UiAct::Game(Action::Combat(CombatAction::Escape)),
            BtnKind::Danger,
            true,
        );
    }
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
    let phone = ctx.lay.phone();
    p.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        padding: UiRect::all(px(10)),
        column_gap: px(12),
        row_gap: px(8),
        // Stretch (not FlexStart): the text column needs a definite height or its scroll area
        // collapses to nothing beside the art in landscape.
        align_items: AlignItems::Stretch,
        flex_direction: if phone {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        ..default()
    })
    .with_children(|r| {
        let img = cache.get(images, sprite);
        let art = if phone || ctx.lay.compact {
            96.0
        } else {
            128.0
        };
        r.spawn((
            ImageNode::new(img),
            Node {
                width: px(art),
                height: px(art),
                flex_shrink: 0.0,
                align_self: if phone {
                    AlignSelf::Center
                } else {
                    AlignSelf::FlexStart
                },
                ..default()
            },
            BackgroundColor(PANEL),
        ));
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            min_width: px(0),
            ..default()
        })
        .with_children(|c| {
            c.spawn(head(f, &title, HEAD + 3.0, INK));
            // Description, notes and choices scroll together: long text never hides the choices.
            c.spawn(scroll_col()).with_children(|list| {
                list.spawn(text(f, &desc, BODY, SHADE));
                if !info.is_empty() {
                    list.spawn(text(f, &info, SMALL + 1.0, GLOW));
                }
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
                // Landscape phones show the choices in the side panel, always in reach.
                if !ctx.lay.compact {
                    scene_choices_ui(list, ctx);
                }
            });
        });
    });
}

/// The choice buttons of the current scene (inline on portrait/desktop; in the side panel on
/// landscape phones).
pub fn scene_choices_ui(list: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let g = ctx.g;
    let f = ctx.f;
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
}

// ---- Shop ----------------------------------------------------------------------------------------

/// "vs <equipped>: +1.5 dmg" style comparison of a candidate item against the hero's gear.
pub fn compare_item(hero: &gloam_core::hero::Hero, it: &Item) -> Option<String> {
    fn avg(d: Dice) -> f32 {
        d.count as f32 * (d.sides as f32 + 1.0) / 2.0 + d.bonus as f32
    }
    match &it.kind {
        ItemKind::Weapon(w) => {
            let cur = hero.weapons.iter().find_map(|x| match &x.kind {
                ItemKind::Weapon(o) if o.reach == w.reach => Some(o),
                _ => None,
            })?;
            let dd = avg(w.damage) - avg(cur.damage);
            let dh = w.hit_bonus as i32 - cur.hit_bonus as i32;
            Some(format!("vs {}: {:+.1} dmg, {:+} to hit", cur.name, dd, dh))
        }
        ItemKind::Armor { reduction, .. } => {
            let cur = hero.armor.as_ref()?;
            let ItemKind::Armor {
                name,
                reduction: r0,
            } = &cur.kind
            else {
                return None;
            };
            Some(format!(
                "vs {}: {:+.1} armor",
                name,
                avg(*reduction) - avg(*r0)
            ))
        }
        _ => None,
    }
}

fn confirm_sell(hero: usize, slot: InvSlot, it: &Item, price: u32) -> UiAct {
    let act = UiAct::Game(Action::Sell { hero, slot });
    let valuable = price >= 60
        || matches!(
            it.kind,
            ItemKind::Weapon(_) | ItemKind::Armor { .. } | ItemKind::Chip(_) | ItemKind::Implant(_)
        );
    if valuable {
        UiAct::Ask(
            format!("Sell {} for {price} scrip?", it.name()),
            Box::new(act),
        )
    } else {
        act
    }
}

pub fn shop_view(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let Phase::Shop(shop) = &ctx.g.phase else {
        return;
    };
    let f = ctx.f;
    let g = ctx.g;
    let phone = ctx.lay.phone();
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
        flex_shrink: 0.0,
        ..row()
    })
    .with_children(|r| {
        r.spawn(head(f, title, HEAD + 2.0, INK));
        r.spawn(text(f, format!("Scrip: {}", g.scrip), BODY, GLOW));
    });
    let selling = phone && ctx.ui.shop_tab == ShopTab::Sell && shop.buys;
    p.spawn(Node {
        padding: UiRect::axes(px(10), px(0)),
        flex_wrap: FlexWrap::Wrap,
        flex_shrink: 0.0,
        ..row()
    })
    .with_children(|r| {
        r.spawn(text(
            f,
            if selling { "Sell from:" } else { "Buy for:" },
            SMALL,
            SHADE,
        ));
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
            flex_wrap: if phone {
                FlexWrap::NoWrap
            } else {
                FlexWrap::Wrap
            },
            flex_direction: if phone {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            column_gap: px(6),
            row_gap: px(6),
            padding: UiRect::all(px(10)),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        bevy::ui_widgets::ScrollArea,
    ))
    .with_children(|grid| {
        if selling {
            let hero = &g.heroes[buyer];
            let mut any = false;
            for (slot, it) in inventory(hero) {
                any = true;
                let price = it.value * shop.buy_rate / 100;
                button(
                    grid,
                    f,
                    format!("{} +{price}s", it.name()),
                    Some(&it.summary()),
                    confirm_sell(buyer, slot, it, price),
                    BtnKind::Normal,
                    true,
                );
            }
            if !any {
                grid.spawn(text(f, "Nothing to sell.", BODY, DIM));
            }
            return;
        }
        for (i, it) in shop.stock.iter().enumerate() {
            let hero = &g.heroes[buyer];
            let room = it.slot() == Slot::Armor || hero.has_room(it.slot());
            let afford = g.scrip >= it.value;
            let mut hint = if !afford {
                "Too expensive".to_string()
            } else if !room {
                "No room: sell or drop something first".to_string()
            } else {
                it.summary()
            };
            if afford
                && room
                && let Some(cmp) = compare_item(hero, it)
            {
                hint = format!("{hint}\n{cmp}");
            }
            grid.spawn(Node {
                width: if phone { percent(100) } else { px(250) },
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

/// Phone: Buy/Sell tabs and the leave button under the list.
pub fn shop_phone_bar(p: &mut ChildSpawnerCommands, ctx: &Ctx) {
    let Phase::Shop(shop) = &ctx.g.phase else {
        return;
    };
    let f = ctx.f;
    if shop.buys {
        segmented(
            p,
            f,
            vec![
                (
                    "Buy".into(),
                    UiAct::ShopTab(ShopTab::Buy),
                    ctx.ui.shop_tab == ShopTab::Buy,
                ),
                (
                    format!("Sell ({}%)", shop.buy_rate),
                    UiAct::ShopTab(ShopTab::Sell),
                    ctx.ui.shop_tab == ShopTab::Sell,
                ),
            ],
        );
    }
    button(
        p,
        f,
        "Leave the shop",
        None,
        UiAct::Game(Action::Continue),
        BtnKind::Primary,
        true,
    );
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
                    confirm_sell(h, slot, it, price),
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
    })
    .insert((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(16)),
            row_gap: px(12),
            flex_grow: 1.0,
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
    ));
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
                width: percent(100),
                max_width: px(480),
                aspect_ratio: Some(16.0 / 9.0),
                flex_shrink: 0.0,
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
                width: percent(100),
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
    // Phones (portrait) and landscape phones use the full-screen sheet; roomy windows get a dialog.
    let phone = ctx.lay.phone() || ctx.lay.compact;
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: safe_padding(ctx.lay),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        GlobalZIndex(10),
    ))
    .with_children(|ov| {
        ov.spawn((
            Node {
                width: if phone { percent(100) } else { percent(94) },
                height: if phone { percent(100) } else { percent(92) },
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(10)),
                row_gap: px(8),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Stretch,
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(SHADE),
        ))
        .with_children(|m| match ctx.ui.modal {
            Modal::Inventory | Modal::Crew => inventory_modal(m, ctx, cache, images),
            Modal::Log => {
                header(m, ctx, "Chronicle");
                m.spawn(scroll_col()).with_children(|l| {
                    for line in visible_log(ctx, 400).into_iter().rev() {
                        l.spawn(text(ctx.f, &line.text, SMALL + 1.0, tone_color(line.tone)));
                    }
                });
            }
            Modal::Pause => {
                header(m, ctx, "Paused");
                m.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8),
                        width: percent(100),
                        max_width: px(380),
                        align_self: AlignSelf::Center,
                        flex_shrink: 1.0,
                        min_height: px(0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    bevy::ui_widgets::ScrollArea,
                ))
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
                    button(
                        c,
                        ctx.f,
                        "Abandon expedition",
                        Some("Ends this run and records it. Cannot be undone."),
                        UiAct::Ask(
                            "Abandon this expedition? The run is recorded and the save is deleted."
                                .into(),
                            Box::new(UiAct::Abandon),
                        ),
                        BtnKind::Danger,
                        true,
                    );
                });
            }
            Modal::Settings => {
                header(m, ctx, "Settings");
                m.spawn(scroll_col()).with_children(|c| {
                    menu::settings_panel(c, ctx.f, ctx.settings);
                });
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
        flex_shrink: 0.0,
        ..row()
    })
    .with_children(|r| {
        r.spawn(head(ctx.f, title, HEAD + 3.0, INK));
        icon_button(r, ctx.f, "Close", UiAct::Modal(Modal::None), true);
    });
}

fn slot_kind(slot: InvSlot) -> &'static str {
    match slot {
        InvSlot::Weapon(_) => "Weapon",
        InvSlot::Armor => "Armor",
        InvSlot::Chip(_) => "Sigil chip",
        InvSlot::Implant(_) => "Cyberware",
        InvSlot::Pack(_) => "Item",
    }
}

fn slot_state(slot: InvSlot) -> &'static str {
    match slot {
        InvSlot::Weapon(_) => " (wielded)",
        InvSlot::Armor => " (worn)",
        InvSlot::Chip(_) => " (loaded)",
        InvSlot::Implant(_) => " (installed)",
        InvSlot::Pack(_) => "",
    }
}

fn passes(filter: InvFilter, slot: InvSlot) -> bool {
    match filter {
        InvFilter::All => true,
        InvFilter::Weapons => matches!(slot, InvSlot::Weapon(_)),
        InvFilter::Armor => matches!(slot, InvSlot::Armor),
        InvFilter::Sigils => matches!(slot, InvSlot::Chip(_)),
        InvFilter::Cyber => matches!(slot, InvSlot::Implant(_)),
        InvFilter::Gear => matches!(slot, InvSlot::Pack(_)),
    }
}

fn inventory_modal(
    m: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let g = ctx.g;
    let f = ctx.f;
    let phone = ctx.lay.phone() || ctx.lay.compact;
    let hi = ctx.ui.inv_hero.min(g.heroes.len().saturating_sub(1));
    let hero = &g.heroes[hi];
    let in_combat = matches!(g.phase, Phase::Combat(_));
    let can_manage = !in_combat && hero.alive;
    // Phone: Crew opens on the sheet, Bag on the items; the tab switches freely afterwards.
    let tab = if phone { ctx.ui.inv_tab } else { InvTab::Items };
    m.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::FlexStart,
        flex_shrink: 0.0,
        ..row()
    })
    .with_children(|r| {
        r.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(4),
            row_gap: px(4),
            flex_shrink: 1.0,
            ..row()
        })
        .with_children(|tabs| {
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
    if phone {
        segmented(
            m,
            f,
            vec![
                (
                    format!("Items {}", inventory(hero).len()),
                    UiAct::InvTab(InvTab::Items),
                    tab == InvTab::Items,
                ),
                (
                    "Sheet".into(),
                    UiAct::InvTab(InvTab::Sheet),
                    tab == InvTab::Sheet,
                ),
            ],
        );
    }
    m.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        column_gap: px(10),
        align_items: AlignItems::Stretch,
        flex_direction: if phone {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        ..default()
    })
    .with_children(|body| {
        if !phone || tab == InvTab::Sheet {
            sheet_pane(body, ctx, cache, images, hi, phone);
        }
        if !phone || tab == InvTab::Items {
            items_pane(body, ctx, cache, images, hi, can_manage, in_combat, phone);
        }
    });
}

fn sheet_pane(
    body: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    hi: usize,
    phone: bool,
) {
    let g = ctx.g;
    let f = ctx.f;
    let hero = &g.heroes[hi];
    let (mut node, scroll) = scroll_col();
    if !phone {
        node.flex_grow = 0.0;
        node.flex_basis = auto();
        node.width = px(270);
    }
    body.spawn((node, scroll)).with_children(|c| {
        c.spawn(row()).with_children(|r| {
            let img = cache.get(
                images,
                Sprite::Hero(hero.appearance.seed, hero.archetype as u8),
            );
            r.spawn((
                ImageNode::new(img),
                Node {
                    width: px(if phone { 72 } else { 56 }),
                    height: px(if phone { 72 } else { 56 }),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            r.spawn(col()).with_children(|cc| {
                cc.spawn(head(f, &hero.name, HEAD + 1.0, INK));
                cc.spawn(text(
                    f,
                    format!(
                        "{}  Level {}  Kills {}",
                        hero.archetype.name(),
                        hero.level,
                        hero.kills
                    ),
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
            c.spawn(text(f, format!("  {}", a.usage()), SMALL - 1.0, SHADE));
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
                        gloam_core::scenario::get(gloam_core::scenario::Kind::Contact, *id).name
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
}

#[allow(clippy::too_many_arguments)]
fn items_pane(
    body: &mut ChildSpawnerCommands,
    ctx: &Ctx,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    hi: usize,
    can_manage: bool,
    in_combat: bool,
    phone: bool,
) {
    let g = ctx.g;
    let f = ctx.f;
    let hero = &g.heroes[hi];
    // Item list with filter chips.
    body.spawn(Node {
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        min_width: px(0),
        row_gap: px(6),
        ..default()
    })
    .with_children(|col_| {
        col_.spawn(text(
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
        segmented(
            col_,
            f,
            [
                ("All", InvFilter::All),
                ("Wpn", InvFilter::Weapons),
                ("Armor", InvFilter::Armor),
                ("Sigil", InvFilter::Sigils),
                ("Cyber", InvFilter::Cyber),
                ("Gear", InvFilter::Gear),
            ]
            .into_iter()
            .map(|(l, fl)| (l.to_string(), UiAct::InvFilter(fl), ctx.ui.inv_filter == fl))
            .collect(),
        );
        col_.spawn(scroll_col()).with_children(|list| {
            let items: Vec<_> = inventory(hero)
                .into_iter()
                .filter(|(slot, _)| passes(ctx.ui.inv_filter, *slot))
                .collect();
            if items.is_empty() {
                list.spawn(text(f, "Nothing here.", BODY, DIM));
            }
            for (slot, it) in items {
                let sel = ctx.ui.inv_sel == Some(slot);
                list.spawn(row()).with_children(|r| {
                    let ic = cache.get(images, Sprite::Icon(item_icon(it)));
                    let isz = if phone { 32.0 } else { 24.0 };
                    r.spawn((
                        ImageNode::new(ic),
                        Node {
                            width: px(isz),
                            height: px(isz),
                            flex_shrink: 0.0,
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
                        button_sel(
                            w,
                            f,
                            format!("{}{}", it.name(), slot_state(slot)),
                            Some(&if matches!(slot, InvSlot::Armor) {
                                it.summary()
                            } else {
                                format!("{}: {}", slot_kind(slot), it.summary())
                            }),
                            UiAct::InvSelect(if sel { None } else { Some(slot) }),
                            BtnKind::Quiet,
                            true,
                            sel,
                        );
                    });
                });
            }
        });
    });
    // Detail / actions for the selected item (bottom sheet on phones, right column on desktop).
    let mut node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(5),
        flex_shrink: 0.0,
        ..default()
    };
    if phone {
        node.max_height = px((ctx.lay.h * 0.42).max(160.0));
        node.overflow = Overflow::scroll_y();
        node.border = UiRect::top(px(1));
        node.padding = UiRect::top(px(6));
    } else {
        node.width = px(210);
    }
    let mut e = body.spawn((node, BorderColor::all(DIM)));
    if phone {
        e.insert(bevy::ui_widgets::ScrollArea);
    }
    e.with_children(|a| {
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
        a.spawn(text(
            f,
            format!("{} - worth {} scrip", slot_kind(slot), item.value),
            SMALL,
            GLOW,
        ));
        a.spawn(text(f, item.summary(), SMALL + 1.0, SHADE));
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
                    if can_manage {
                        None
                    } else {
                        Some("Not during combat or while down")
                    },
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
                let cmp = compare_item(other, item);
                button(
                    a,
                    f,
                    format!("Give to {}", other.name),
                    cmp.as_deref(),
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
            UiAct::Ask(
                format!(
                    "Drop {} here? You can pick it up again from the floor.",
                    item.name()
                ),
                Box::new(UiAct::Game(Action::Drop { hero: hi, slot })),
            ),
            BtnKind::Danger,
            can_manage,
        );
    });
}
