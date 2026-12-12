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

pub fn save_game(game: &Game) {
    match game.to_save() {
        Ok(s) => write_file(SAVE_FILE, &s),
        Err(e) => warn!("save failed: {e}"),
    }
}

pub fn load_game() -> Option<Game> {
    let data = read_file(SAVE_FILE)?;
    match Game::from_save(&data) {
        Ok(g) => Some(g),
        Err(e) => {
            warn!("ignoring unreadable save: {e}");
            None
        }
    }
}

pub fn has_save() -> bool {
    data_dir().join(SAVE_FILE).exists()
}

pub fn delete_save() {
    let _ = std::fs::remove_file(data_dir().join(SAVE_FILE));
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
