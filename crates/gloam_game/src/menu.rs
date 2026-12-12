//! Main menu, settings, how-to-play, credits and records.

use crate::gfx::{Sprite, SpriteCache};
use crate::persist::{self, Settings};
use crate::theme::*;
use crate::ui::*;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

pub fn rebuild_menu(
    mut commands: Commands,
    mut ui: ResMut<Ui>,
    roots: Query<Entity, With<UiRoot>>,
    fonts: Res<Fonts>,
    settings: Res<Settings>,
    mut cache: ResMut<SpriteCache>,
    mut images: ResMut<Assets<Image>>,
) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    clear_root(&mut commands, &roots);
    let f = &*fonts;
    let title = cache.get(&mut images, Sprite::Title);
    let art = cache.get(&mut images, Sprite::MenuArt);
    let page = ui.menu;
    let help_page = ui.help_page;
    commands.spawn(root_node()).with_children(|root| {
        root.spawn(Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(12)),
            row_gap: px(8),
            ..default()
        })
        .with_children(|c| match page {
            MenuPage::Main => {
                c.spawn((
                    ImageNode::new(art),
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    ZIndex(-1),
                ));
                c.spawn(Node {
                    height: px(20),
                    ..default()
                });
                c.spawn((
                    ImageNode::new(title),
                    Node {
                        width: px(480),
                        height: px(120),
                        ..default()
                    },
                ));
                c.spawn(text(
                    f,
                    "Descend through the neon dark beneath Kethra",
                    BODY,
                    SHADE,
                ));
                c.spawn(Node {
                    height: px(10),
                    ..default()
                });
                c.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    width: px(300),
                    ..default()
                })
                .with_children(|m| {
                    let has = persist::has_save();
                    if has {
                        button(
                            m,
                            f,
                            "Continue expedition",
                            None,
                            UiAct::Continue,
                            BtnKind::Primary,
                            true,
                        );
                    }
                    button(
                        m,
                        f,
                        "New expedition",
                        None,
                        UiAct::NewGame,
                        if has {
                            BtnKind::Normal
                        } else {
                            BtnKind::Primary
                        },
                        true,
                    );
                    button(
                        m,
                        f,
                        "How to play",
                        None,
                        UiAct::Menu(MenuPage::Help),
                        BtnKind::Normal,
                        true,
                    );
                    button(
                        m,
                        f,
                        "Settings",
                        None,
                        UiAct::Menu(MenuPage::Settings),
                        BtnKind::Normal,
                        true,
                    );
                    button(
                        m,
                        f,
                        "Hall of records",
                        None,
                        UiAct::Menu(MenuPage::Records),
                        BtnKind::Normal,
                        true,
                    );
                    button(
                        m,
                        f,
                        "Credits",
                        None,
                        UiAct::Menu(MenuPage::Credits),
                        BtnKind::Normal,
                        true,
                    );
                    if !cfg!(target_os = "android") {
                        button(m, f, "Quit", None, UiAct::Quit, BtnKind::Quiet, true);
                    }
                });
            }
            MenuPage::Settings => {
                c.spawn(head(f, "Settings", TITLE, INK));
                settings_panel(c, f, &settings);
                button(
                    c,
                    f,
                    "Back",
                    None,
                    UiAct::Menu(MenuPage::Main),
                    BtnKind::Primary,
                    true,
                );
            }
            MenuPage::Help => {
                help_panel(c, f, help_page);
                button(
                    c,
                    f,
                    "Back",
                    None,
                    UiAct::Menu(MenuPage::Main),
                    BtnKind::Primary,
                    true,
                );
            }
            MenuPage::Credits => {
                c.spawn(head(f, "Credits", TITLE, INK));
                scroll_text(c, f, CREDITS);
                button(
                    c,
                    f,
                    "Back",
                    None,
                    UiAct::Menu(MenuPage::Main),
                    BtnKind::Primary,
                    true,
                );
            }
            MenuPage::Records => {
                c.spawn(head(f, "Hall of records", TITLE, INK));
                let recs = persist::load_records();
                let body = if recs.is_empty() {
                    "No expeditions recorded yet. Gloamgrid waits.".to_string()
                } else {
                    recs.iter()
                        .map(|r| {
                            format!(
                                "{} — {}. Depth {}, {} boss(es), {} kills, {} scrip.",
                                r.party, r.outcome, r.depth, r.bosses, r.kills, r.scrip
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n\n")
                };
                scroll_text(c, f, &body);
                button(
                    c,
                    f,
                    "Back",
                    None,
                    UiAct::Menu(MenuPage::Main),
                    BtnKind::Primary,
                    true,
                );
            }
        });
    });
}

pub fn scroll_text(p: &mut ChildSpawnerCommands, f: &Fonts, body: &str) {
    p.spawn((
        ScrollArea,
        Node {
            width: percent(90),
            max_width: px(720),
            flex_grow: 1.0,
            flex_basis: px(0),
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

pub fn settings_panel(p: &mut ChildSpawnerCommands, f: &Fonts, s: &Settings) {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        width: px(460),
        ..default()
    })
    .with_children(|c| {
        let pct = |v: f32| format!("{}%", (v * 100.0).round() as i32);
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
        stepper(
            c,
            f,
            "Text & interface size",
            &pct(s.ui_scale),
            UiAct::Set(SettingAct::Scale(-0.1)),
            UiAct::Set(SettingAct::Scale(0.1)),
        );
        if !cfg!(target_os = "android") {
            toggle(
                c,
                f,
                "Fullscreen",
                s.fullscreen,
                UiAct::Set(SettingAct::Fullscreen),
            );
        }
        toggle(
            c,
            f,
            "Reduce motion (no shake or floating numbers)",
            s.reduce_motion,
            UiAct::Set(SettingAct::ReduceMotion),
        );
        toggle(
            c,
            f,
            "Show dice rolls in the log",
            s.show_rolls,
            UiAct::Set(SettingAct::ShowRolls),
        );
        toggle(c, f, "Tutorial tips", s.tips, UiAct::Set(SettingAct::Tips));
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
        r.spawn(text(f, label, BODY, INK));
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
    p.spawn(head(
        f,
        format!("How to play ({}/{}): {title}", page + 1, HELP.len()),
        HEAD + 3.0,
        INK,
    ));
    scroll_text(p, f, body);
    p.spawn(row()).with_children(|r| {
        button(
            r,
            f,
            "< Prev",
            None,
            UiAct::HelpPage(page.saturating_sub(1)),
            BtnKind::Quiet,
            page > 0,
        );
        button(
            r,
            f,
            "Next >",
            None,
            UiAct::HelpPage((page + 1).min(HELP.len() - 1)),
            BtnKind::Quiet,
            page + 1 < HELP.len(),
        );
    });
}

const CREDITS: &str = "GLOAMGRID

An original fantasy-cyberpunk dungeon crawler.

Design, programming, procedural pixel art and synthesized audio were created with AI assistance (Claude Code by Anthropic). All sprites and sounds are generated in code; no generative image models and no third-party art or audio were used.

Fonts: VT323 by Peter Hull and Silkscreen by Jason Kottke, both under the SIL Open Font License 1.1.

Built with Rust and the Bevy engine. Third-party software licences: see THIRD_PARTY_NOTICES.txt.

Thank you for descending.";
