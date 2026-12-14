//! Reusable, layout-aware building blocks shared by every screen.

use crate::layout::Layout;
use crate::theme::*;
use crate::ui::*;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

/// Padding that keeps content out of system bars, notches and gesture zones.
pub fn safe_padding(lay: &Layout) -> UiRect {
    UiRect {
        left: px(lay.insets.left),
        right: px(lay.insets.right),
        top: px(lay.insets.top),
        bottom: px(lay.insets.bottom),
    }
}

/// Vertical scroll container (touch-drag and wheel scrolling).
pub fn scroll_col() -> (Node, ScrollArea) {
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
        ScrollArea,
    )
}

/// A row of equally sized tab/segment buttons. Each item: (label, action, selected).
pub fn segmented(p: &mut ChildSpawnerCommands, f: &Fonts, items: Vec<(String, UiAct, bool)>) {
    p.spawn(Node {
        column_gap: px(4),
        width: percent(100),
        ..row()
    })
    .with_children(|r| {
        for (label, act, sel) in items {
            r.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|w| {
                button_sel(w, f, label, None, act, BtnKind::Quiet, true, sel);
            });
        }
    });
}

/// A bordered card container node.
pub fn card(highlight: bool) -> (Node, BackgroundColor, BorderColor) {
    (
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(8)),
            row_gap: px(4),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(if highlight { GLOW } else { DIM }),
    )
}

/// A thin spacer.
pub fn gap(h: f32) -> Node {
    Node {
        height: px(h),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Small coloured text tag (always has a text label: colour is never the only cue).
pub fn tag(p: &mut ChildSpawnerCommands, f: &Fonts, label: &str, color: Color) {
    p.spawn((
        Node {
            padding: UiRect::axes(px(5), px(1)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(color),
    ))
    .with_child(text(f, label, SMALL - 2.0, color));
}

/// Full-screen dim layer with a centred confirmation dialog.
pub fn confirm_dialog(root: &mut ChildSpawnerCommands, f: &Fonts, lay: &Layout, msg: &str) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: safe_padding(lay),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        GlobalZIndex(30),
    ))
    .with_children(|ov| {
        ov.spawn((
            Node {
                width: percent(92),
                max_width: px(420),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(14)),
                row_gap: px(10),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(ACCENT),
        ))
        .with_children(|d| {
            d.spawn(head(f, "Are you sure?", HEAD + 2.0, ACCENT_HI));
            d.spawn(text(f, msg, BODY, INK));
            d.spawn(Node {
                column_gap: px(8),
                ..row()
            })
            .with_children(|r| {
                for (label, act, kind) in [
                    ("Cancel", UiAct::ConfirmNo, BtnKind::Normal),
                    ("Yes", UiAct::ConfirmYes, BtnKind::Danger),
                ] {
                    r.spawn(Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|w| {
                        button(w, f, label, None, act, kind, true);
                    });
                }
            });
        });
    });
}
