//! Save files and settings on disk (desktop: %APPDATA%; Android: app-internal storage).

use bevy::prelude::*;
use gloam_core::Game;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const SAVE_FILE: &str = "expedition.json";
const SETTINGS_FILE: &str = "settings.json";
const RECORDS_FILE: &str = "records.json";

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(p) = bevy::android::ANDROID_APP
            .get()
            .and_then(|a| a.internal_data_path())
        {
            return p;
        }
        PathBuf::from("/data/data/app.gloamgrid.delver/files")
    }
    #[cfg(not(target_os = "android"))]
    {
        // Test/dev override so automated runs never touch a player's real saves.
        if let Some(p) = std::env::var_os("GLOAMGRID_DATA_DIR") {
            return PathBuf::from(p);
        }
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("XDG_DATA_HOME"))
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Gloamgrid")
    }
}

/// Write atomically (temp file + rename) so an interrupted write never corrupts a save.
fn write_file(name: &str, data: &str) {
    let dir = data_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        warn!("cannot create data dir {dir:?}: {e}");
        return;
    }
    let tmp = dir.join(format!("{name}.tmp"));
    let path = dir.join(name);
    if let Err(e) = std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, &path)) {
        warn!("cannot write {path:?}: {e}");
    }
}

fn read_file(name: &str) -> Option<String> {
    std::fs::read_to_string(data_dir().join(name)).ok()
}

/// Save the expedition. The previous good save is kept as `expedition.json.bak` so a crash or a
/// bad write never costs more than the last action.
pub fn save_game(game: &Game) {
    match game.to_save() {
        Ok(s) => {
            let path = data_dir().join(SAVE_FILE);
            if path.exists() {
                let _ = std::fs::copy(&path, data_dir().join(format!("{SAVE_FILE}.bak")));
            }
            write_file(SAVE_FILE, &s)
        }
        Err(e) => warn!("save failed: {e}"),
    }
}

/// Load the expedition; falls back to the backup if the main file is unreadable. An unreadable
/// file is never deleted: it is moved aside as `expedition.unreadable.json` for recovery.
pub fn load_game() -> Option<Game> {
    for name in [SAVE_FILE.to_string(), format!("{SAVE_FILE}.bak")] {
        let Some(data) = read_file(&name) else {
            continue;
        };
        match Game::from_save(&data) {
            Ok(g) => return Some(g),
            Err(e) => {
                warn!("unreadable save {name}: {e}");
                if name == SAVE_FILE {
                    let dir = data_dir();
                    let _ = std::fs::copy(dir.join(&name), dir.join("expedition.unreadable.json"));
                }
            }
        }
    }
    None
}

pub fn has_save() -> bool {
    data_dir().join(SAVE_FILE).exists()
}

/// One-line description of the saved expedition for the Continue button.
pub fn save_summary() -> Option<String> {
    let g = load_game()?;
    let names: Vec<String> = g.heroes.iter().map(|h| h.name.clone()).collect();
    let best = g.heroes.iter().map(|h| h.level).max().unwrap_or(1);
    Some(format!(
        "{} - depth {}, level {}",
        names.join(", "),
        g.dungeon.depth,
        best
    ))
}

pub fn delete_save() {
    let dir = data_dir();
    let _ = std::fs::remove_file(dir.join(SAVE_FILE));
    let _ = std::fs::remove_file(dir.join(format!("{SAVE_FILE}.bak")));
}

#[derive(Resource, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: f32,
    pub sfx: f32,
    /// Text/UI size multiplier.
    pub ui_scale: f32,
    pub fullscreen: bool,
    pub reduce_motion: bool,
    pub show_rolls: bool,
    pub tips: bool,
    pub seen_tips: Vec<String>,
    /// Text size multiplier (separate from the interface scale).
    pub text_scale: f32,
    /// Readable sans font for body text.
    pub readable_font: bool,
    /// Screen shake on hits (also off when `reduce_motion`).
    pub screen_shake: bool,
    /// No flashes or full-screen colour pulses.
    pub reduce_flash: bool,
    /// On-screen movement pad on the touch layout.
    pub dpad: bool,
    /// Skip combat floaters/animations.
    pub fast_combat: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            music: 0.6,
            sfx: 0.8,
            ui_scale: 1.0,
            fullscreen: cfg!(target_os = "android"),
            reduce_motion: false,
            show_rolls: true,
            tips: true,
            seen_tips: vec![],
            text_scale: 1.0,
            readable_font: cfg!(target_os = "android"),
            screen_shake: true,
            reduce_flash: false,
            dpad: true,
            fast_combat: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        read_file(SETTINGS_FILE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Ok(s) = serde_json::to_string_pretty(self) {
            write_file(SETTINGS_FILE, &s);
        }
    }
}

/// Hall of the fallen / victorious: one line per finished expedition.
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Record {
    pub party: String,
    pub depth: u32,
    pub bosses: u32,
    pub kills: u32,
    pub scrip: u32,
    pub outcome: String,
}

pub fn load_records() -> Vec<Record> {
    read_file(RECORDS_FILE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn add_record(r: Record) {
    let mut all = load_records();
    all.insert(0, r);
    all.truncate(20);
    if let Ok(s) = serde_json::to_string(&all) {
        write_file(RECORDS_FILE, &s);
    }
}
