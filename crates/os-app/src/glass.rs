// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! GreenLemonStudio's Liquid Glass (General ▸ Display ▸ Liquid Glass): floating windows let a little of what is behind
//! them (the wallpaper, other windows) show through, and catch a soft light along their top edge. Maximized windows
//! stay opaque: nothing is behind them. It stands aside when macOS's Accessibility ▸ Display ▸ Reduce transparency is
//! on, read once per run.

use std::sync::OnceLock;

use os_ui::{Canvas, Color, Rect};

/// How opaque a glass window is.
pub const SEE: f32 = 0.9;

/// Whether macOS asks apps for less transparency. Read with `defaults` the first time, off where that isn't there.
pub fn reduce_transparency() -> bool {
    static REDUCE: OnceLock<bool> = OnceLock::new();
    *REDUCE.get_or_init(|| {
        if !cfg!(target_os = "macos") {
            return false;
        }
        std::process::Command::new("/usr/bin/defaults")
            .args(["read", "com.apple.universalaccess", "reduceTransparency"])
            .output()
            .ok()
            .is_some_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "1")
    })
}

#[cfg(test)]
thread_local! {
    /// Tests paint without glass, so their pixels don't depend on the machine, unless one turns it on here.
    pub static FORCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether windows are glass now.
pub fn on() -> bool {
    #[cfg(test)]
    if !FORCE.with(std::cell::Cell::get) {
        return false;
    }
    crate::prefs::check(&crate::prefs::LIQUID_GLASS) && !reduce_transparency()
}

/// The light a glass window at `r` catches: a bright hairline along its top and a glow fading down from it.
pub fn sheen(c: &mut Canvas, r: Rect) {
    if r.w < 4.0 || r.h < 4.0 {
        return;
    }
    let white = Color::rgb(0xffffff);
    let glow = Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, (r.h * 0.25).min(28.0));
    c.fill_rect_gradient(glow, white.with_alpha(26), white.with_alpha(0), 0.0);
    c.fill_rect(Rect::new(r.x + 2.0, r.y, r.w - 4.0, 1.0), white.with_alpha(82));
    c.fill_rect(Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0), white.with_alpha(20));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_paint_without_glass_unless_they_ask() {
        assert!(!on());
        FORCE.with(|f| f.set(true));
        assert_eq!(on(), crate::prefs::check(&crate::prefs::LIQUID_GLASS) && !reduce_transparency());
        FORCE.with(|f| f.set(false));
    }

    #[test]
    fn the_sheen_lights_the_top_edge() {
        let mut c = Canvas::new(40, 40, 1.0).expect("canvas");
        c.clear(Color::rgb(0x202020));
        sheen(&mut c, Rect::new(5.0, 5.0, 30.0, 30.0));
        let mut px = vec![0u32; 40 * 40];
        c.copy_to_xrgb(&mut px);
        let lum = |p: u32| (p >> 16 & 0xff) + (p >> 8 & 0xff) + (p & 0xff);
        assert!(lum(px[5 * 40 + 20]) > lum(px[30 * 40 + 20]), "the top edge is brighter than the body");
        assert_eq!(px[0], px[39 * 40 + 39], "nothing outside the window changes");
    }
}
