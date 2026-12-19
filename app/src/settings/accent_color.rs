//! Custom UI accent color and matching Brasita mascot palette.

use brasa_errors::report_if_error;
use brasaui::{AppContext, ModelContext, SingletonEntity};
use enum_iterator::Sequence;
use pathfinder_color::ColorU;
use serde::{Deserialize, Serialize};
use settings::macros::define_settings_group;
use settings::{Setting as _, SupportedPlatforms, SyncToCloud};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Sequence,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Accent color override for Brasa's UI and Brasita mascot.")]
pub enum AccentColorPreset {
    #[default]
    Default,
    Orange,
    Blue,
    Cyan,
    Green,
    Purple,
    Pink,
    Red,
    Yellow,
}

impl AccentColorPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Theme",
            Self::Orange => "Brasa",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Green => "Green",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
            Self::Red => "Red",
            Self::Yellow => "Gold",
        }
    }

    /// Solid accent override, or `None` to keep the active theme's accent.
    pub fn color(self) -> Option<ColorU> {
        let rgb = match self {
            Self::Default => return None,
            Self::Orange => (255, 122, 47),
            Self::Blue => (59, 130, 246),
            Self::Cyan => (6, 182, 212),
            Self::Green => (34, 197, 94),
            Self::Purple => (168, 85, 247),
            Self::Pink => (236, 72, 153),
            Self::Red => (239, 68, 68),
            Self::Yellow => (234, 179, 8),
        };
        Some(ColorU::new(rgb.0, rgb.1, rgb.2, 255))
    }

    /// Lighter highlight shade paired with this accent color, derived from `fallback` when using
    /// the active theme's accent.
    pub fn soft_highlight_for(self, fallback: ColorU) -> ColorU {
        let rgb = match self {
            Self::Default => {
                let mix =
                    |channel: u8| channel.saturating_add(((255 - channel) as u16 * 2 / 5) as u8);
                return ColorU::new(mix(fallback.r), mix(fallback.g), mix(fallback.b), 255);
            }
            Self::Orange => (255, 183, 77),
            Self::Blue => (147, 197, 253),
            Self::Cyan => (103, 232, 249),
            Self::Green => (134, 239, 172),
            Self::Purple => (216, 180, 254),
            Self::Pink => (249, 168, 212),
            Self::Red => (252, 165, 165),
            Self::Yellow => (253, 224, 71),
        };
        ColorU::new(rgb.0, rgb.1, rgb.2, 255)
    }

    /// Bundled Brasita pixel-art SVG path matching this accent color.
    pub fn mascot_svg_path(self) -> &'static str {
        match self {
            Self::Default | Self::Orange => "bundled/svg/brasita-color.svg",
            Self::Blue => "bundled/svg/brasita-color-blue.svg",
            Self::Cyan => "bundled/svg/brasita-color-cyan.svg",
            Self::Green => "bundled/svg/brasita-color-green.svg",
            Self::Purple => "bundled/svg/brasita-color-purple.svg",
            Self::Pink => "bundled/svg/brasita-color-pink.svg",
            Self::Red => "bundled/svg/brasita-color-red.svg",
            Self::Yellow => "bundled/svg/brasita-color-yellow.svg",
        }
    }
}

impl settings_value::SettingsValue for AccentColorPreset {}

define_settings_group!(AccentColorSettings, settings: [
    accent_color: AccentColor {
        type: AccentColorPreset,
        default: AccentColorPreset::Default,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.accent_color",
        description: "Accent color override for Brasa's UI and Brasita mascot.",
    },
    colored_toolbar_mascot: ColoredToolbarMascot {
        type: bool,
        default: true,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        surface: settings::SettingSurfaces::GUI,
        private: false,
        toml_path: "appearance.colored_toolbar_mascot",
        description: "Show the full-color recolored Brasita mascot in the top toolbar.",
    },
]);

impl AccentColorSettings {
    pub fn current(app: &AppContext) -> AccentColorPreset {
        *Self::as_ref(app).accent_color.value()
    }

    pub fn colored_toolbar_mascot(app: &AppContext) -> bool {
        *Self::as_ref(app).colored_toolbar_mascot.value()
    }

    pub fn set_preset(&mut self, preset: AccentColorPreset, ctx: &mut ModelContext<Self>) {
        if *self.accent_color.value() != preset {
            report_if_error!(self.accent_color.set_value(preset, ctx));
        }
    }

    pub fn set_colored_toolbar_mascot(&mut self, enabled: bool, ctx: &mut ModelContext<Self>) {
        if *self.colored_toolbar_mascot.value() != enabled {
            report_if_error!(self.colored_toolbar_mascot.set_value(enabled, ctx));
        }
    }
}
