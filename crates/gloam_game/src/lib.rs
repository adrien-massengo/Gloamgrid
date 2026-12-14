//! Gloamgrid — Bevy front-end shared by Windows and Android.
//!
//! All rules live in `gloam_core`; this crate only presents state and forwards input.

mod autopilot;
mod create;
mod gesture;
mod gfx;
mod layout;
mod menu;
mod persist;
mod play;
mod sound;
mod theme;
mod ui;
mod views;
mod widgets;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy::winit::{UpdateMode, WinitSettings};
use std::time::Duration;

/// Entry point for both platforms (`bevy_main` generates the Android glue).
#[bevy_main]
pub fn main() {
    let settings = persist::Settings::load();
    let mode = if settings.fullscreen && !cfg!(target_os = "android") {
        bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else if cfg!(target_os = "android") {
        bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    } else {
        bevy::window::WindowMode::Windowed
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Gloamgrid".into(),
                        resolution: dev_window_size().unwrap_or(WindowResolution::new(1280, 720)),
                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 320.0,
                            min_height: 320.0,
                            ..default()
                        },
                        mode,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        // Turn-based: cap at ~30 updates/s while focused, near-idle when in the background.
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::reactive(Duration::from_millis(33)),
            unfocused_mode: UpdateMode::reactive_low_power(Duration::from_secs(1)),
        })
        .insert_resource(ClearColor(theme::BG))
        .insert_resource(settings)
        .init_resource::<gfx::SpriteCache>()
        .add_plugins((sound::SoundPlugin, ui::UiPlugin, autopilot::AutopilotPlugin))
        .add_systems(Startup, (theme::load_fonts, spawn_camera))
        .add_systems(Update, play::animate_fx)
        .run();
}

/// Developer aid: `GLOAMGRID_WINDOW=390x844` opens the desktop window at a phone's logical size,
/// used for responsive-layout screenshots (not an Android runtime test).
fn dev_window_size() -> Option<WindowResolution> {
    let v = std::env::var("GLOAMGRID_WINDOW").ok()?;
    let (w, h) = v.split_once('x')?;
    Some(WindowResolution::new(w.parse().ok()?, h.parse().ok()?))
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
