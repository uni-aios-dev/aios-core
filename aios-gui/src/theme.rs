#[derive(Clone)]
pub struct AiosTheme {
    pub accent: egui::Color32,
    pub success: egui::Color32,
    pub warning: egui::Color32,
    pub danger: egui::Color32,
    pub info: egui::Color32,
    pub muted: egui::Color32,
    pub surface: egui::Color32,
    pub surface_alt: egui::Color32,
    pub button_bg: egui::Color32,
    pub border: egui::Color32,
    pub text: egui::Color32,
    pub text_dim: egui::Color32,
}

impl Default for AiosTheme {
    fn default() -> Self {
        Self {
            accent: egui::Color32::from_rgb(0, 200, 220),
            success: egui::Color32::from_rgb(50, 200, 80),
            warning: egui::Color32::from_rgb(240, 180, 30),
            danger: egui::Color32::from_rgb(230, 60, 60),
            info: egui::Color32::from_rgb(100, 160, 255),
            muted: egui::Color32::from_rgb(165, 165, 185),
            surface: egui::Color32::from_rgb(24, 24, 32),
            surface_alt: egui::Color32::from_rgb(34, 34, 46),
            button_bg: egui::Color32::from_rgb(46, 46, 62),
            border: egui::Color32::from_rgb(58, 58, 74),
            text: egui::Color32::from_rgb(235, 235, 245),
            text_dim: egui::Color32::from_rgb(155, 155, 175),
        }
    }
}

impl AiosTheme {
    /// Build the runtime palette from persisted desktop settings.
    pub fn from_settings(settings: &crate::desktop_settings::DesktopSettings) -> Self {
        let mut theme = Self::default();
        let [r, g, b] = settings.accent;
        theme.accent = egui::Color32::from_rgb(r, g, b);
        theme
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        let visuals = &mut style.visuals;

        visuals.dark_mode = true;
        visuals.override_text_color = None;
        visuals.hyperlink_color = self.accent;
        visuals.faint_bg_color = egui::Color32::TRANSPARENT;
        visuals.extreme_bg_color = egui::Color32::from_rgb(30, 30, 42);
        visuals.code_bg_color = egui::Color32::from_rgb(36, 36, 50);
        visuals.warn_fg_color = self.warning;
        visuals.error_fg_color = self.danger;
        visuals.panel_fill = self.surface;
        visuals.window_fill = self.surface;
        visuals.window_stroke = egui::Stroke::new(1.0_f32, self.border);

        for w in [
            &mut visuals.widgets.noninteractive,
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            w.bg_stroke = egui::Stroke::new(1.0_f32, self.border);
        }

        visuals.widgets.noninteractive.bg_fill = self.surface_alt;
        visuals.widgets.noninteractive.weak_bg_fill = self.surface_alt;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, self.text);
        visuals.widgets.inactive.bg_fill = self.button_bg;
        visuals.widgets.inactive.weak_bg_fill = self.button_bg;
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, self.text);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(58, 58, 78);
        visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(58, 58, 78);
        visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, self.accent);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(70, 70, 94);
        visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(70, 70, 94);
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, self.accent);
        visuals.widgets.open.bg_fill = egui::Color32::from_rgb(70, 70, 94);
        visuals.widgets.open.weak_bg_fill = egui::Color32::from_rgb(70, 70, 94);
        visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, self.accent);
        let alpha = 60u16;
        let premultiply = |channel: u8| (u16::from(channel) * alpha / 255) as u8;
        visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(
            premultiply(self.accent.r()),
            premultiply(self.accent.g()),
            premultiply(self.accent.b()),
            alpha as u8,
        );
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, self.accent);

        ctx.set_style(style);
    }

    pub fn priority_color(&self, priority: &str) -> egui::Color32 {
        match priority {
            "Critical" => self.danger,
            "High" => self.warning,
            "Normal" => self.success,
            "Low" => self.info,
            _ => self.muted,
        }
    }

    pub fn state_color(&self, state: &str) -> egui::Color32 {
        match state {
            "Running" | "Active" | "Installed" => self.success,
            "Ready" | "Loaded" => self.info,
            "Suspended" | "Frozen" | "UpdateAvailable" => self.warning,
            "Crashed" | "Error" | "Deprecated" => self.danger,
            "Terminated" | "Unloaded" | "Available" => self.muted,
            _ => self.text,
        }
    }
}
