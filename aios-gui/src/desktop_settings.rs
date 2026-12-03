//! Persisted desktop customization: wallpaper, accent color, taskbar widgets,
//! icon layout and window behavior.
//!
//! The settings are stored as human-readable JSON in
//! `<AIOS_DATA_DIR>/desktop_settings.json`; the optional session file
//! `desktop_session.json` remembers which windows were open between runs.
//! Every loader falls back to [`DesktopSettings::default`] so a corrupt or
//! partial file never blocks the desktop from starting.

use crate::desktop::DesktopApp;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Smallest UI zoom factor offered by the settings window.
pub const MIN_UI_SCALE: f32 = 0.8;
/// Largest UI zoom factor offered by the settings window.
pub const MAX_UI_SCALE: f32 = 1.4;
/// Smallest desktop-icon scale offered by the settings window.
pub const MIN_ICON_SCALE: f32 = 0.8;
/// Largest desktop-icon scale offered by the settings window.
pub const MAX_ICON_SCALE: f32 = 1.5;

/// Built-in desktop wallpapers. Each preset is a two-stop vertical gradient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Wallpaper {
    /// Near-black blue used by the original desktop.
    #[default]
    Midnight,
    /// Neutral charcoal.
    Graphite,
    /// Deep blue ocean.
    Ocean,
    /// Blue-to-violet aurora.
    Aurora,
    /// Warm sunset.
    Sunset,
    /// Dark green forest.
    Forest,
    /// Single flat dark shade.
    Solid,
}

impl Wallpaper {
    /// Every preset in display order.
    pub const ALL: [Self; 7] = [
        Self::Midnight,
        Self::Graphite,
        Self::Ocean,
        Self::Aurora,
        Self::Sunset,
        Self::Forest,
        Self::Solid,
    ];

    /// Russian display name used by the settings window.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Midnight => "Полночь",
            Self::Graphite => "Графит",
            Self::Ocean => "Океан",
            Self::Aurora => "Аврора",
            Self::Sunset => "Закат",
            Self::Forest => "Лес",
            Self::Solid => "Тёмный",
        }
    }

    /// Top and bottom colors of the vertical gradient.
    pub fn colors(self) -> (egui::Color32, egui::Color32) {
        let rgb = |r, g, b| egui::Color32::from_rgb(r, g, b);
        match self {
            Self::Midnight => (rgb(18, 22, 44), rgb(8, 10, 20)),
            Self::Graphite => (rgb(44, 46, 54), rgb(18, 19, 24)),
            Self::Ocean => (rgb(10, 50, 90), rgb(4, 16, 38)),
            Self::Aurora => (rgb(18, 40, 72), rgb(62, 24, 90)),
            Self::Sunset => (rgb(90, 40, 50), rgb(26, 14, 32)),
            Self::Forest => (rgb(24, 54, 38), rgb(8, 20, 16)),
            Self::Solid => (rgb(20, 20, 28), rgb(20, 20, 28)),
        }
    }

    /// Readable text color placed on top of the gradient preview.
    pub fn text_color(self) -> egui::Color32 {
        let (top, bottom) = self.colors();
        let lum = |c: egui::Color32| {
            0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b())
        };
        if (lum(top) + lum(bottom)) * 0.5 > 150.0 {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        }
    }
}

/// User-tunable desktop configuration persisted between GUI runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopSettings {
    /// Background gradient preset.
    pub wallpaper: Wallpaper,
    /// Accent color as sRGB.
    pub accent: [u8; 3],
    /// Whole-UI zoom factor (`0.8`..=`1.4`).
    pub ui_scale: f32,
    /// Render application shortcuts on the desktop surface.
    pub show_desktop_icons: bool,
    /// Desktop shortcut size multiplier (`0.8`..=`1.5`).
    pub icon_scale: f32,
    /// Show the centered AIOS greeting and keyboard hints.
    pub show_desktop_hints: bool,
    /// Show the local clock in the taskbar.
    pub show_clock: bool,
    /// Show AI tier, RAM and IPC counters in the taskbar.
    pub show_taskbar_metrics: bool,
    /// Show the Wi-Fi/battery status line in the taskbar.
    pub show_taskbar_sys: bool,
    /// Show the voice/manual command controls in the taskbar.
    pub show_voice_control: bool,
    /// Offset new windows so several open windows do not overlap exactly.
    pub stagger_windows: bool,
    /// Reopen the windows that were open when the GUI last closed.
    pub remember_windows: bool,
    /// Open the System Dashboard automatically on the next start.
    pub open_dashboard_on_start: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            wallpaper: Wallpaper::default(),
            accent: [0, 200, 220],
            ui_scale: 1.0,
            show_desktop_icons: true,
            icon_scale: 1.0,
            show_desktop_hints: true,
            show_clock: true,
            show_taskbar_metrics: true,
            show_taskbar_sys: true,
            show_voice_control: true,
            stagger_windows: true,
            remember_windows: false,
            open_dashboard_on_start: false,
        }
    }
}

impl DesktopSettings {
    /// Clamp numeric fields after loading a hand-edited file.
    pub fn normalize(&mut self) {
        self.ui_scale = self.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
        self.icon_scale = self.icon_scale.clamp(MIN_ICON_SCALE, MAX_ICON_SCALE);
    }
}

/// Data directory shared with the rest of the GUI.
fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("AIOS_DATA_DIR").unwrap_or_else(|_| "aios_data".into()))
}

/// Path of the persisted desktop settings.
pub fn settings_path() -> PathBuf {
    data_dir().join("desktop_settings.json")
}

/// Path of the persisted open-window session.
pub fn session_path() -> PathBuf {
    data_dir().join("desktop_session.json")
}

/// Load desktop settings, falling back to defaults on any I/O or JSON error.
pub fn load() -> DesktopSettings {
    let path = settings_path();
    let mut settings = std::fs::read_to_string(&path)
        .ok()
        .and_then(|json| serde_json::from_str::<DesktopSettings>(&json).ok())
        .unwrap_or_default();
    settings.normalize();
    settings
}

/// Persist desktop settings as pretty JSON.
pub fn save(settings: &DesktopSettings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    std::fs::write(&path, json).map_err(|error| error.to_string())
}

/// Load the last open-window list; an absent or corrupt file means no session.
pub fn load_session() -> Vec<DesktopApp> {
    std::fs::read_to_string(session_path())
        .ok()
        .and_then(|json| serde_json::from_str::<Vec<DesktopApp>>(&json).ok())
        .unwrap_or_default()
}

/// Persist the current open-window list.
pub fn save_session(apps: &[DesktopApp]) -> Result<(), String> {
    let path = session_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let json = serde_json::to_string_pretty(apps).map_err(|error| error.to_string())?;
    std::fs::write(&path, json).map_err(|error| error.to_string())
}

/// Build the two-triangle mesh used as the desktop background.
pub fn gradient_mesh(rect: egui::Rect, wallpaper: Wallpaper) -> egui::Mesh {
    let (top, bottom) = wallpaper.colors();
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::DesktopApp;

    #[test]
    fn defaults_are_inside_supported_ranges() {
        let settings = DesktopSettings::default();
        assert!((MIN_UI_SCALE..=MAX_UI_SCALE).contains(&settings.ui_scale));
        assert!((MIN_ICON_SCALE..=MAX_ICON_SCALE).contains(&settings.icon_scale));
        assert_eq!(settings.wallpaper, Wallpaper::Midnight);
        assert_eq!(settings.accent, [0, 200, 220]);
    }

    #[test]
    fn settings_roundtrip_through_json() {
        let settings = DesktopSettings {
            wallpaper: Wallpaper::Aurora,
            accent: [255, 120, 190],
            show_clock: false,
            remember_windows: true,
            ..DesktopSettings::default()
        };
        let json = serde_json::to_string(&settings).expect("serialize settings");
        let restored: DesktopSettings = serde_json::from_str(&json).expect("deserialize settings");
        assert_eq!(settings, restored);
    }

    #[test]
    fn partial_json_uses_defaults_for_missing_fields() {
        let restored: DesktopSettings =
            serde_json::from_str(r#"{"wallpaper":"ocean","accent":[10,20,30]}"#)
                .expect("deserialize partial settings");
        assert_eq!(restored.wallpaper, Wallpaper::Ocean);
        assert_eq!(restored.accent, [10, 20, 30]);
        assert!(restored.show_desktop_icons);
        assert_eq!(restored.ui_scale, 1.0);
    }

    #[test]
    fn normalize_clamps_hand_edited_scales() {
        let mut settings = DesktopSettings {
            ui_scale: 9.0,
            icon_scale: 0.1,
            ..DesktopSettings::default()
        };
        settings.normalize();
        assert_eq!(settings.ui_scale, MAX_UI_SCALE);
        assert_eq!(settings.icon_scale, MIN_ICON_SCALE);
    }

    #[test]
    fn every_wallpaper_has_a_name_and_gradient() {
        let mut names = Vec::new();
        for wallpaper in Wallpaper::ALL {
            assert!(!wallpaper.label().is_empty());
            let (top, bottom) = wallpaper.colors();
            assert_ne!(top, egui::Color32::TRANSPARENT);
            assert_ne!(bottom, egui::Color32::TRANSPARENT);
            names.push(wallpaper.label());
        }
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Wallpaper::ALL.len());
    }

    #[test]
    fn session_roundtrip_through_json() {
        let apps = vec![DesktopApp::Settings, DesktopApp::Files];
        let json = serde_json::to_string(&apps).expect("serialize session");
        let restored: Vec<DesktopApp> = serde_json::from_str(&json).expect("deserialize session");
        assert_eq!(restored, apps);
    }
}
