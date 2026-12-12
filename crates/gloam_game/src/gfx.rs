//! Converts procedural `gloam_assets` bitmaps into cached GPU textures.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use gloam_assets::{Bitmap, PALETTE, sprites};
use gloam_core::combat::{Enemy, EnemySource};
use std::collections::HashMap;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Sprite {
    Monster(u8),
    Boss(u8),
    Contact(u8),
    Site(u8),
    Hero(u32, u8),
    Special(String),
    /// theme, kind, exits, variant
    Tile(u8, u8, [bool; 4], u32),
    Door(bool),
    Icon(&'static str),
    Title,
    Backdrop(u8),
    Ending(u8),
    MenuArt,
}

#[derive(Resource, Default)]
pub struct SpriteCache {
    map: HashMap<Sprite, Handle<Image>>,
}

fn to_image(b: &Bitmap) -> Image {
    let mut data = Vec::with_capacity(b.px.len() * 4);
    for p in &b.px {
        data.extend_from_slice(&PALETTE[(*p as usize).min(15)]);
    }
    let mut img = Image::new(
        Extent3d {
            width: b.w.max(1),
            height: b.h.max(1),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        if data.is_empty() { vec![0; 4] } else { data },
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}

impl SpriteCache {
    pub fn get(&mut self, images: &mut Assets<Image>, key: Sprite) -> Handle<Image> {
        if let Some(h) = self.map.get(&key) {
            return h.clone();
        }
        let bmp = match &key {
            Sprite::Monster(id) => sprites::monster_sprite(*id),
            Sprite::Boss(id) => sprites::boss_sprite(*id),
            Sprite::Contact(id) => sprites::contact_sprite(*id),
            Sprite::Site(id) => sprites::site_sprite(*id),
            Sprite::Hero(seed, arch) => sprites::hero_sprite(*seed, *arch),
            Sprite::Special(name) => sprites::special_sprite(name),
            Sprite::Tile(theme, kind, exits, variant) => {
                sprites::tile_bitmap(*theme, *kind, *exits, *variant)
            }
            Sprite::Door(locked) => sprites::door_bitmap(*locked),
            Sprite::Icon(name) => sprites::icon(name),
            Sprite::Title => sprites::title_bitmap(),
            Sprite::Backdrop(t) => sprites::backdrop(*t),
            Sprite::Ending(k) => sprites::ending_art(*k),
            Sprite::MenuArt => sprites::menu_art(),
        };
        let h = images.add(to_image(&bmp));
        self.map.insert(key, h.clone());
        h
    }
}

/// Which sprite represents an enemy.
pub fn enemy_sprite(e: &Enemy) -> Sprite {
    match e.source {
        EnemySource::Monster(id) => Sprite::Monster(id),
        EnemySource::Boss(id) => Sprite::Boss(id),
        EnemySource::Contact(id) => Sprite::Contact(id),
        EnemySource::Other => Sprite::Special(e.name.clone()),
    }
}

/// Icon name for an item.
pub fn item_icon(item: &gloam_core::items::Item) -> &'static str {
    use gloam_core::items::{ItemKind, Potion, Reach, WeaponSpecial};
    match &item.kind {
        ItemKind::Weapon(w) if matches!(w.special, Some(WeaponSpecial::BreachCharge { .. })) => {
            "breach"
        }
        ItemKind::Weapon(w) if w.reach == Reach::Ranged && w.damage.sides >= 8 => "rifle",
        ItemKind::Weapon(w) if w.reach == Reach::Ranged => "pistol",
        ItemKind::Weapon(_) => "sword",
        ItemKind::Armor { .. } => "armor",
        ItemKind::Chip(_) => "chip",
        ItemKind::Implant(_) => "implant",
        ItemKind::Potion(Potion::Healing(_)) | ItemKind::Potion(_) => "stim",
        ItemKind::AccessChit => "chit",
        ItemKind::OverrideKey => "override_key",
        ItemKind::BypassRig => "bypass_rig",
        ItemKind::ScoutDrone => "drone",
        ItemKind::LumenLens { .. } => "lens",
        ItemKind::ServoGauntlets => "gauntlets",
        ItemKind::PhaseSoles => "soles",
        ItemKind::FocusTab { .. } => "focus_tab",
        ItemKind::RapportPatch => "patch",
        ItemKind::SecondBreathCoil => "coil",
        ItemKind::Ghostcloak => "cloak",
        ItemKind::ThreatCodex => "codex",
        ItemKind::ShieldCell { .. } => "shield_cell",
        ItemKind::NutrientBrick => "brick",
        ItemKind::Salvage => "salvage",
    }
}
