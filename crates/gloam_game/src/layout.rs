//! Responsive layout: decides the UI scale, the layout class and the safe-area insets.
//!
//! One set of screens serves every device; they ask [`Layout`] which arrangement to build.
//! * [`Class::Phone`]  — portrait / narrow windows (phones, portrait tablets, narrow desktop windows):
//!   a thumb-friendly single column with a bottom action area.
//! * [`Class::Wide`]   — landscape and desktop: map plus side panel. `compact` marks short landscape
//!   windows (landscape phones) where chrome is trimmed.
//!
//! All sizes in the UI are "canvas units"; `UiScale` maps them to device-independent pixels, so a
//! 48-unit button is never smaller than ~48dp on phones.

use crate::persist::Settings;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Class {
    Phone,
    #[default]
    Wide,
}

/// Safe-area insets in canvas units (system bars, notches, gesture zones).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Insets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Layout {
    pub class: Class,
    /// Visible area in canvas units.
    pub w: f32,
    pub h: f32,
    /// Short landscape window (landscape phone): trims chrome.
    pub compact: bool,
    /// Touch-first presentation (Android, or a portrait layout).
    pub touch: bool,
    pub insets: Insets,
    /// Minimum interactive size in canvas units.
    pub touch_min: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            class: Class::Wide,
            w: 880.0,
            h: 495.0,
            compact: false,
            touch: false,
            insets: Insets::default(),
            touch_min: 34.0,
        }
    }
}

impl Layout {
    pub fn phone(&self) -> bool {
        self.class == Class::Phone
    }

    /// Classify a window of `w` x `h` device-independent pixels. Pure, for tests.
    pub fn classify(w: f32, h: f32, user_scale: f32) -> (Class, bool, f32) {
        let user = user_scale.clamp(0.8, 1.5);
        let portrait = h > w * 1.02;
        if portrait {
            // Width-driven: 360 units across at 1x, up to 1.5x on tablets.
            let s = (w / 360.0).clamp(0.7, 1.5) * user;
            (Class::Phone, false, s)
        } else if h < 480.0 {
            // Landscape phone. Height is the scarce axis, so the canvas is ~360 units tall and
            // the scale never drops below 1.0: a 48-unit control is then a true >=48dp target
            // (the v1.1.0 scale of h/400 gave 43dp controls *and* a 400-unit canvas that the
            // 48-unit touch sizing overflowed).
            let s = (h / 360.0).clamp(0.85, 1.4).min(w / 640.0) * user;
            (Class::Wide, true, s)
        } else {
            let s = (w / 880.0).min(h / 495.0).max(0.3) * user;
            (Class::Wide, false, s)
        }
    }
}

/// Minimum touch size: 48 canvas units on phones (>=48dp at scale>=1), 34 on desktop.
pub fn touch_min(class: Class, touch: bool) -> f32 {
    if class == Class::Phone || touch {
        48.0
    } else {
        34.0
    }
}

#[cfg(target_os = "android")]
fn android_insets(scale_factor: f32, ui_scale: f32) -> Insets {
    // Content rect = window area not covered by system bars / display cutouts (physical px).
    let Some(app) = bevy::android::ANDROID_APP.get() else {
        return conservative_android_insets();
    };
    let Some(win) = app.native_window() else {
        return conservative_android_insets();
    };
    let (ww, wh) = (win.width() as f32, win.height() as f32);
    let r = app.content_rect();
    if ww <= 0.0 || wh <= 0.0 || r.right <= r.left || r.bottom <= r.top {
        return conservative_android_insets();
    }
    let k = 1.0 / (scale_factor * ui_scale).max(0.01);
    let c = conservative_android_insets();
    Insets {
        left: (r.left.max(0) as f32 * k).max(c.left),
        top: (r.top.max(0) as f32 * k).max(c.top),
        right: ((ww - r.right as f32).max(0.0) * k).max(c.right),
        bottom: ((wh - r.bottom as f32).max(0.0) * k).max(c.bottom),
    }
}

/// Immersive mode hides the bars, but edge gestures still live in the outer few dp: keep
/// controls out of them.
#[cfg(target_os = "android")]
fn conservative_android_insets() -> Insets {
    Insets {
        top: 10.0,
        bottom: 16.0,
        left: 8.0,
        right: 8.0,
    }
}

/// Desktop simulation of system bars / cutouts: `GLOAMGRID_INSETS=left,top,right,bottom` (canvas units).
#[cfg(not(target_os = "android"))]
fn sim_insets() -> Insets {
    static I: std::sync::OnceLock<Insets> = std::sync::OnceLock::new();
    *I.get_or_init(|| {
        let v: Vec<f32> = std::env::var("GLOAMGRID_INSETS")
            .ok()
            .map(|s| s.split(',').filter_map(|p| p.trim().parse().ok()).collect())
            .unwrap_or_default();
        match v[..] {
            [left, top, right, bottom] => Insets {
                top,
                bottom,
                left,
                right,
            },
            _ => Insets::default(),
        }
    })
}

/// Touch-first presentation: always on Android; `GLOAMGRID_TOUCH=1` simulates it on desktop
/// (landscape phones use 48-unit controls, which desktop-sized windows never exercise).
fn force_touch() -> bool {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *T.get_or_init(|| cfg!(target_os = "android") || std::env::var_os("GLOAMGRID_TOUCH").is_some())
}

pub fn update_layout(
    windows: Query<&Window, With<PrimaryWindow>>,
    settings: Res<Settings>,
    mut layout: ResMut<Layout>,
    mut scale: ResMut<UiScale>,
    mut ui: ResMut<crate::ui::Ui>,
) {
    let Ok(win) = windows.single() else { return };
    let (w, h) = (win.width(), win.height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    let (class, compact, s) = Layout::classify(w, h, settings.ui_scale);
    if (scale.0 - s).abs() > 0.001 {
        scale.0 = s;
    }
    let touch = force_touch() || class == Class::Phone;
    #[cfg(target_os = "android")]
    let insets = android_insets(win.scale_factor(), s);
    #[cfg(not(target_os = "android"))]
    let insets = sim_insets();
    let new = Layout {
        class,
        w: w / s,
        h: h / s,
        compact,
        touch,
        insets,
        touch_min: touch_min(class, touch),
    };
    if *layout != new {
        let rebuild = layout.class != new.class
            || layout.compact != new.compact
            || (layout.w - new.w).abs() > 0.5
            || (layout.h - new.h).abs() > 0.5
            || layout.insets != new.insets;
        *layout = new;
        crate::theme::set_touch_min(new.touch_min);
        if rebuild {
            ui.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes() {
        for (w, h, class) in [
            (360.0, 640.0, Class::Phone),
            (360.0, 800.0, Class::Phone),
            (390.0, 844.0, Class::Phone),
            (412.0, 915.0, Class::Phone),
            (768.0, 1024.0, Class::Phone),
            (640.0, 360.0, Class::Wide),
            (800.0, 360.0, Class::Wide),
            (1280.0, 720.0, Class::Wide),
            (1920.0, 1080.0, Class::Wide),
        ] {
            let (c, _, s) = Layout::classify(w, h, 1.0);
            assert_eq!(c, class, "{w}x{h}");
            assert!(s > 0.5, "{w}x{h} scale {s}");
            // 48-unit controls must be >= 44dp on phones.
            if class == Class::Phone {
                assert!(48.0 * s >= 47.9, "{w}x{h}: touch target {}dp", 48.0 * s);
            }
        }
    }

    #[test]
    fn landscape_phone_is_compact() {
        let (c, compact, s) = Layout::classify(800.0, 360.0, 1.0);
        assert_eq!(c, Class::Wide);
        assert!(compact);
        assert!(s >= 0.99, "scale {s}");
        // Short landscape windows get a ~360-unit-tall canvas, never less than 48dp per 48 units.
        for (w, h) in [
            (640.0, 360.0),
            (844.0, 390.0),
            (915.0, 412.0),
            (800.0, 360.0),
        ] {
            let (_, compact, s) = Layout::classify(w, h, 1.0);
            assert!(compact);
            assert!(s >= 1.0, "{w}x{h}: scale {s}");
            assert!(h / s <= 361.0, "{w}x{h}: canvas height {}", h / s);
            assert!(w / s >= 639.0, "{w}x{h}: canvas width {}", w / s);
        }
    }
}
