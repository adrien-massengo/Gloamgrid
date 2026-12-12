//! Procedural neon pixel art: monsters, bosses, contacts, heroes, sites, tiles, icons and UI chrome.
//!
//! Everything is drawn in code from shape primitives (see `canvas`) using the shared palette
//! (`crate::PALETTE`) and is fully deterministic. Ids are indices into the core content tables.
use crate::Bitmap;

mod bosses;
mod canvas;
mod contacts;
mod icons;
mod monsters;
mod sites;
mod world;

pub use canvas::{Cv, ascii};

/// 32x32 monster sprite for monster id 0..36. Unknown ids give a generic creature.
pub fn monster_sprite(id: u8) -> Bitmap {
    monsters::monster(id)
}
/// 32x32 sprite for custom creatures that are not in the bestiary, by name (hex-drones, echoes...).
pub fn special_sprite(name: &str) -> Bitmap {
    monsters::special(name)
}
/// 48x48 boss sprite for boss ids 0..10.
pub fn boss_sprite(id: u8) -> Bitmap {
    bosses::boss(id)
}
/// 160x90 ending / defeat illustration: 0 = sector victory, 1 = Severed, 2 = Claimed, 3 = defeat.
pub fn ending_art(kind: u8) -> Bitmap {
    bosses::ending(kind)
}
/// 32x32 contact portrait for contact id 0..36.
pub fn contact_sprite(id: u8) -> Bitmap {
    contacts::contact(id)
}
/// 32x32 Delver; the seed varies the look, `archetype` (0..6, see `Archetype::ALL`) the outfit.
pub fn hero_sprite(seed: u32, archetype: u8) -> Bitmap {
    contacts::hero(seed, archetype)
}
/// 64x40 illustration for site id 0..40.
pub fn site_sprite(id: u8) -> Bitmap {
    sites::site(id)
}
/// 64x64 floor tile. `theme` 0..5 = sector 1..5, kind 0=entrance, 1=room, 2=corridor; exits are N,E,S,W.
pub fn tile_bitmap(theme: u8, kind: u8, exits: [bool; 4], variant: u32) -> Bitmap {
    world::tile(theme, kind, exits, variant)
}
/// 16x16 door set in a bulkhead.
pub fn door_bitmap(locked: bool) -> Bitmap {
    world::door(locked)
}
/// 16x16 UI icon by name (items, statuses, abilities); unknown names give a small diamond.
pub fn icon(name: &str) -> Bitmap {
    icons::icon(name)
}
/// 24x24 nine-slice UI frame (8px corners, transparent centre).
pub fn frame_bitmap() -> Bitmap {
    world::frame()
}
/// ~192x48 "GLOAMGRID" wordmark.
pub fn title_bitmap() -> Bitmap {
    world::title()
}
/// 160x90 sector backdrop (theme 0..5) for combat and scenes.
pub fn backdrop(theme: u8) -> Bitmap {
    world::backdrop(theme)
}
/// 192x108 title-screen illustration (the descent into the Grid).
pub fn menu_art() -> Bitmap {
    world::menu_art()
}
/// 64x64 application icon.
pub fn app_icon() -> Bitmap {
    world::app_icon()
}
