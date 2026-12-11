// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! GreenLemonStudio's own look (GreenLemonStudio): the pale pink accent and the theme names it ships.
//!
//! The themes themselves are `.flstheme` files in `themes/`, listed first in [`crate::presets::PRESETS`];
//! "Original" is the stock Lemon skin, listed by Settings > Theme ahead of every preset.

use crate::Color;

/// The signature pale pink accent, #F4C2D7.
pub const ACCENT: Color = Color::rgb(0xF4C2D7);

/// The name the stock Lemon skin goes by in GreenLemonStudio's theme list.
pub const ORIGINAL: &str = "Original";

/// GreenLemonStudio's own presets, in the order `PRESETS` lists them.
pub const THEMES: [&str; 5] = ["Rose nuit", "Sombre", "Green Lemon", "Rose pâle", "Clair"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::PRESETS;

    #[test]
    fn own_themes_lead_the_presets() {
        let names: Vec<&str> = PRESETS.iter().take(THEMES.len()).map(|(n, _)| *n).collect();
        assert_eq!(names, THEMES);
    }

    #[test]
    fn dark_pink_themes_wear_the_accent() {
        for name in ["Rose nuit", "Sombre"] {
            let text = PRESETS.iter().find(|(n, _)| *n == name).unwrap().1;
            let th = crate::FlTheme::parse(text);
            assert_eq!(th.selected, Some(ACCENT), "{name}");
        }
    }
}
