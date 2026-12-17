//! Main menu, settings, how-to-play, credits and records.

use crate::create::big_button;
use crate::gfx::{Sprite, SpriteCache};
use crate::layout::Layout;
use crate::persist::{self, Settings};
use crate::theme::*;
use crate::ui::*;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

#[allow(clippy::too_many_arguments)]
pub fn rebuild_menu(
    mut commands: Commands,
    mut ui: ResMut<Ui>,
    roots: Query<Entity, With<UiRoot>>,
    fonts: Res<Fonts>,
    settings: Res<Settings>,
    layout: Res<Layout>,
    mut cache: ResMut<SpriteCache>,
    mut images: ResMut<Assets<Image>>,
) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    clear_root(&mut commands, &roots);
    let f = &*fonts;
    let l = &*layout;
    let title = cache.get(&mut images, Sprite::Title);
    let art = cache.get(&mut images, Sprite::MenuArt);
    let page = ui.menu;
    let help_page = ui.help_page;
    let ins = l.insets;
    commands.spawn(root_node()).with_children(|root| {
        root.spawn(Node {
            width: percent(100),
            height: percent(100),
            min_width: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect {
                left: px(12.0 + ins.left),
                right: px(12.0 + ins.right),
                top: px(8.0 + ins.top),
                bottom: px(10.0 + ins.bottom),
            },
            row_gap: px(8),
            ..default()
        })
        .with_children(|c| match page {
            MenuPage::Main => main_page(c, f, l, title, art),
            MenuPage::Settings => {
                page_frame(c, f, "Settings", |body| {
                    settings_panel(body, f, &settings);
                });
            }
            MenuPage::Help => {
                c.spawn(Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(8),
                    ..default()
                })
                .with_children(|h| help_panel(h, f, help_page));
                back_bar(c, f);
            }
            MenuPage::Credits => {
                c.spawn(head(f, "Credits", TITLE, INK));
                scroll_text(c, f, CREDITS);
                back_bar(c, f);
            }
            MenuPage::Records => {
                page_frame(c, f, "Hall of records", |body| records_list(body, f));
            }
        });
    });
}

fn main_page(
    c: &mut ChildSpawnerCommands,
    f: &Fonts,
    l: &Layout,
    title: Handle<Image>,
    art: Handle<Image>,
) {
    c.spawn((
        ImageNode::new(art),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        ZIndex(-1),
    ));
    let side = l.compact;
    // Title block and button block; side by side on short landscape windows.
    let holder = |c: &mut ChildSpawnerCommands,
                  inner: &mut dyn FnMut(&mut ChildSpawnerCommands)| {
        c.spawn(Node {
            width: percent(100),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            flex_direction: if side {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            align_items: AlignItems::Center,
            justify_content: if side {
                JustifyContent::SpaceEvenly
            } else {
                JustifyContent::SpaceBetween
            },
            column_gap: px(16),
            ..default()
        })
        .with_children(|h| inner(h));
    };
    holder(c, &mut |h| {
        h.spawn(Node {
            width: if side { percent(48) } else { percent(100) },
            margin: UiRect::top(px(if side { 0 } else { 16 })),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(8),
            ..default()
        })
        .with_children(|t| {
            t.spawn((
                ImageNode::new(title.clone()),
                Node {
                    width: percent(92),
                    max_width: px(480),
                    aspect_ratio: Some(4.0),
                    ..default()
                },
            ));
            t.spawn(text(
                f,
                "Descend through the neon dark beneath Kethra",
                BODY,
                SHADE,
            ));
        });
        h.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(if l.phone() { 8 } else { 6 }),
                width: if side { percent(46) } else { percent(100) },
                max_width: px(if l.phone() { 480 } else { 340 }),
                // With a saved game the list is taller than a landscape phone: let it scroll.
                max_height: percent(100),
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            bevy::ui_widgets::ScrollArea,
        ))
        .with_children(|m| {
            let summary = persist::save_summary();
            let has = summary.is_some() || persist::has_save();
            if has {
                big_button(
                    m,
                    f,
                    "Continue",
                    summary.as_deref(),
                    UiAct::Continue,
                    BtnKind::Primary,
                    true,
                    false,
                    0.0,
                );
            }
            let items: [(&str, UiAct, bool); 5] = [
                ("New expedition", UiAct::NewGame, !has),
                ("How to play", UiAct::Menu(MenuPage::Help), false),
                ("Settings", UiAct::Menu(MenuPage::Settings), false),
                ("Hall of records", UiAct::Menu(MenuPage::Records), false),
                ("Credits", UiAct::Menu(MenuPage::Credits), false),
            ];
            for (label, act, primary) in items {
                big_button(
                    m,
                    f,
                    label,
                    None,
                    act,
                    if primary {
                        BtnKind::Primary
                    } else {
                        BtnKind::Normal
                    },
                    true,
                    false,
                    0.0,
                );
            }
            if !cfg!(target_os = "android") {
                big_button(
                    m,
                    f,
                    "Quit",
                    None,
                    UiAct::Quit,
                    BtnKind::Quiet,
                    true,
                    false,
                    0.0,
                );
            }
        });
    });
}

/// Pinned Back button at the bottom of a sub-page.
fn back_bar(c: &mut ChildSpawnerCommands, f: &Fonts) {
    c.spawn(Node {
        width: percent(100),
        max_width: px(480),
        ..default()
    })
    .with_children(|b| {
        big_button(
            b,
            f,
            "Back",
            None,
            UiAct::Menu(MenuPage::Main),
            BtnKind::Primary,
            true,
            false,
            1.0,
        );
    });
}

/// Title, a scrolling body and the pinned Back button.
fn page_frame(
    c: &mut ChildSpawnerCommands,
    f: &Fonts,
    title: &str,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    c.spawn(head(f, title, TITLE, INK));
    c.spawn((
        ScrollArea,
        Node {
            width: percent(100),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            overflow: Overflow::scroll_y(),
            padding: UiRect::axes(px(2), px(4)),
            ..default()
        },
    ))
    .with_children(body);
    back_bar(c, f);
}

fn records_list(p: &mut ChildSpawnerCommands, f: &Fonts) {
    let recs = persist::load_records();
    p.spawn(Node {
        width: percent(100),
        max_width: px(560),
        row_gap: px(8),
        ..col()
    })
    .with_children(|list| {
        if recs.is_empty() {
            list.spawn(text(
                f,
                "No expeditions recorded yet. Gloamgrid waits.",
                BODY,
                SHADE,
            ));
        }
        for r in &recs {
            list.spawn((
                Node {
                    padding: UiRect::all(px(10)),
                    border: UiRect::all(px(1)),
                    ..col()
                },
                BackgroundColor(PANEL),
                BorderColor::all(DIM),
            ))
            .with_children(|card| {
                card.spawn(head(f, &r.outcome, HEAD + 1.0, ACCENT_HI));
                card.spawn(text(f, &r.party, BODY, INK));
                card.spawn(text(
                    f,
                    format!(
                        "Depth {}   Bosses {}   Kills {}   Scrip {}",
                        r.depth, r.bosses, r.kills, r.scrip
                    ),
                    SMALL,
                    SHADE,
                ));
            });
        }
    });
}

pub fn scroll_text(p: &mut ChildSpawnerCommands, f: &Fonts, body: &str) {
    p.spawn((
        ScrollArea,
        Node {
            width: percent(100),
            max_width: px(720),
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            padding: UiRect::all(px(12)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(DIM),
    ))
    .with_child(text(f, body, BODY, INK));
}

fn group(p: &mut ChildSpawnerCommands, f: &Fonts, title: &str) {
    p.spawn((
        head(f, title, HEAD - 1.0, CYAN),
        Node {
            margin: UiRect::top(px(8)),
            ..default()
        },
    ));
}

pub fn settings_panel(p: &mut ChildSpawnerCommands, f: &Fonts, s: &Settings) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        width: percent(100),
        max_width: px(460),
        ..default()
    })
    .with_children(|c| {
        let pct = |v: f32| format!("{}%", (v * 100.0).round() as i32);
        let on = |label: &str, v: bool, act: SettingAct, c: &mut ChildSpawnerCommands| {
            toggle(c, f, label, v, UiAct::Set(act));
        };
        group(c, f, "Audio");
        stepper(
            c,
            f,
            "Music",
            &pct(s.music),
            UiAct::Set(SettingAct::Music(-0.1)),
            UiAct::Set(SettingAct::Music(0.1)),
        );
        stepper(
            c,
            f,
            "Sound effects",
            &pct(s.sfx),
            UiAct::Set(SettingAct::Sfx(-0.1)),
            UiAct::Set(SettingAct::Sfx(0.1)),
        );
        group(c, f, "Display");
        stepper(
            c,
            f,
            "Interface size",
            &pct(s.ui_scale),
            UiAct::Set(SettingAct::Scale(-0.1)),
            UiAct::Set(SettingAct::Scale(0.1)),
        );
        stepper(
            c,
            f,
            "Text size",
            &pct(s.text_scale),
            UiAct::Set(SettingAct::TextScale(-0.1)),
            UiAct::Set(SettingAct::TextScale(0.1)),
        );
        on("Readable font", s.readable_font, SettingAct::Readable, c);
        if !cfg!(target_os = "android") {
            on("Fullscreen", s.fullscreen, SettingAct::Fullscreen, c);
        }
        on("Movement pad (touch)", s.dpad, SettingAct::Dpad, c);
        group(c, f, "Comfort");
        on(
            "Reduce motion",
            s.reduce_motion,
            SettingAct::ReduceMotion,
            c,
        );
        on("Screen shake", s.screen_shake, SettingAct::Shake, c);
        on("Reduce flashes", s.reduce_flash, SettingAct::Flash, c);
        on("Fast combat", s.fast_combat, SettingAct::FastCombat, c);
        on("Show dice rolls", s.show_rolls, SettingAct::ShowRolls, c);
        on("Tutorial tips", s.tips, SettingAct::Tips, c);
    });
}

fn stepper(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    label: &str,
    value: &str,
    minus: UiAct,
    plus: UiAct,
) {
    p.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        ..row()
    })
    .with_children(|r| {
        r.spawn((
            text(f, label, BODY, INK),
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            },
        ));
        r.spawn(row()).with_children(|b| {
            icon_button(b, f, "-", minus, true);
            b.spawn((
                text(f, value, BODY, INK),
                Node {
                    width: px(56),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ));
            icon_button(b, f, "+", plus, true);
        });
    });
}

fn toggle(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, on: bool, act: UiAct) {
    button_sel(
        p,
        f,
        format!("[{}] {label}", if on { "x" } else { " " }),
        None,
        act,
        BtnKind::Quiet,
        true,
        on,
    );
}

pub const HELP: [(&str, &str); 7] = [
    (
        "The descent",
        "Gloamgrid is a vertical megacity of tunnels, revealed one door at a time. Open a door and the chamber behind it is born: empty, a scripted site, treasure, a contact, monsters, or a sector BOSS.\n\nFive sectors lie below Kethra: the Sump Terraces, Foundry Veins, Archive Annex, Lattice Cathedral and the Heartwell. Each has its own look, dangers and two bosses.\n\nFell a sector's boss to open the lift down. Break the Hush at the Heartwell to finish the run - by cutting the Tap, or claiming it.",
    ),
    (
        "Abilities and tests",
        "Every delver has four modifiers from -3 to +3:\n\nBRAWN (BRN) - melee, forcing doors.\nREFLEX (REF) - dodging, escaping, traps.\nFOCUS (FOC) - ranged attacks, chips, bargaining.\nGRIT (GRT) - toxins, static, harm.\n\nA test rolls d20 + modifier against a Difficulty Rating (usually 12). A natural 20 always succeeds, a natural 1 always fails.",
    ),
    (
        "Combat",
        "Initiative: a d6 decides who acts first.\n\nOn your turn: attack, run a chip, use an item, parley with a negotiable foe, or escape.\n\nDamage = weapon die minus the target's armour die (minimum 1). When attacked you test REFLEX to dodge; a hit is softened by your armour and any shield cell charge (it soaks damage first and recharges between fights).\n\nEnemies have special rules (shields, toxins, backup, glitches...). Inspect them in the fight panel.",
    ),
    (
        "Chips, implants and luck",
        "CHIPS hold Sigils - lumen-powered programs. Running one is a FOCUS test; each run wears the chip's uses down.\n\nIMPLANTS (2 slots) grant bonuses, usually with a drawback. Some fit sites (grafting racks, clinics) install them.\n\nLUCK: 'Arm Luck' rerolls your next failure for 1 Luck. 'Mighty blow' spends 1 Luck for maximum damage.\n\nDOWN: at 0 HP roll a d6. 4-6 you cling on with 1 HP; 1-3 you die and your gear stays where you fell.",
    ),
    (
        "Doors, tools and loot",
        "Locked doors yield to an access chit (50% burns out), an override key, a bypass rig (FOC DR 10) - or to force: BRAWN DR 14, failure hurts.\n\nScout drones, lumen lenses and breach charges let you peek or tunnel.\n\nEach delver carries 2 weapons, 1 armour, 3 chips, 2 implants and 8 other items. Scrip is shared by the crew. Slain monsters may leave trophies that some contacts want.",
    ),
    (
        "Sites and contacts",
        "Sites are scripted chambers with real choices: shrines, traps, puzzles, vaults, ambushes, even a boss you may provoke on purpose. Options show what they cost and risk; some are gated by items, facts you learned elsewhere, or your crew.\n\nContacts trade, bargain and send you on errands. Faction deeds are remembered across the run: the Meridian Concord, Rustchoir, Wickless, Pale Ledger and the Hush each treat you differently.",
    ),
    (
        "Growing stronger",
        "Every kill earns XP. Fill the bar and each living delver levels up: abilities may rise, max HP increases, you heal and gain Luck. Then visit the outfitter: sells everything, buys at full price.\n\nDifficulty: Rookie (kinder rolls and prices), Veteran (standard), Gridbound (brutal). Optional rules - fixed armour, exploding dice, critical hits - are set when you assemble a crew.",
    ),
];

pub fn help_panel(p: &mut ChildSpawnerCommands, f: &Fonts, page: usize) {
    let page = page.min(HELP.len() - 1);
    let (title, body) = HELP[page];
    p.spawn(head(f, title, HEAD + 3.0, INK));
    scroll_text(p, f, body);
    p.spawn(Node {
        width: percent(100),
        max_width: px(460),
        column_gap: px(8),
        align_items: AlignItems::Stretch,
        ..default()
    })
    .with_children(|r| {
        big_button(
            r,
            f,
            "< Prev",
            None,
            UiAct::HelpPage(page.saturating_sub(1)),
            BtnKind::Quiet,
            page > 0,
            false,
            1.0,
        );
        r.spawn((
            text(f, format!("{}/{}", page + 1, HELP.len()), BODY, SHADE),
            Node {
                align_self: AlignSelf::Center,
                ..default()
            },
        ));
        big_button(
            r,
            f,
            "Next >",
            None,
            UiAct::HelpPage((page + 1).min(HELP.len() - 1)),
            BtnKind::Quiet,
            page + 1 < HELP.len(),
            false,
            1.0,
        );
    });
}

const CREDITS: &str = concat!(
    "GLOAMGRID\nVersion ",
    env!("CARGO_PKG_VERSION"),
    "

An original fantasy-cyberpunk dungeon crawler.

Design, programming, procedural pixel art and synthesized audio were created with AI assistance (Claude Code by Anthropic). All sprites and sounds are generated in code; no generative image models and no third-party art or audio were used.

Licences: the software is available under MIT OR Apache-2.0. The original art, audio and lore are under CC BY 4.0; the name Gloamgrid and its logo are reserved.

Fonts: VT323 by Peter Hull, Silkscreen by Jason Kottke and Atkinson Hyperlegible by the Braille Institute, all under the SIL Open Font License 1.1.

Built with Rust and the Bevy engine. Third-party software licences: see THIRD_PARTY_NOTICES.txt.

Thank you for descending."
);
