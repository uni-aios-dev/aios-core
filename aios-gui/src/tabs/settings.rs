//! Desktop Settings window (F11): wallpaper, accent, UI scale, taskbar
//! widgets, desktop shortcuts and window behavior.

use crate::app::AiosApp;
use crate::desktop_settings::{
    self, DesktopSettings, Wallpaper, MAX_ICON_SCALE, MAX_UI_SCALE, MIN_ICON_SCALE, MIN_UI_SCALE,
};
use crate::theme::AiosTheme;
use crate::widgets::section::section;

/// Accent presets offered as one-click swatches.
const ACCENTS: [(&str, [u8; 3]); 7] = [
    ("Бирюзовый", [0, 200, 220]),
    ("Синий", [90, 160, 255]),
    ("Фиолетовый", [180, 120, 255]),
    ("Зелёный", [80, 210, 120]),
    ("Янтарный", [245, 190, 60]),
    ("Красный", [240, 90, 90]),
    ("Розовый", [255, 120, 190]),
];

/// Render the full settings panel.
pub fn show(ui: &mut egui::Ui, app: &mut AiosApp, theme: &AiosTheme) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("\u{2699} Настройки рабочего стола")
                .color(theme.accent)
                .size(16.0)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(
                    egui::RichText::new("\u{21ba} Сбросить всё")
                        .color(theme.warning)
                        .size(11.0),
                )
                .clicked()
            {
                app.desktop_reset_settings(ui.ctx());
            }
        });
    });
    ui.label(
        egui::RichText::new(
            "Настройте внешний вид рабочего стола, панель задач и поведение окон. \
             Изменения применяются сразу.",
        )
        .color(theme.text_dim)
        .size(11.0),
    );
    ui.separator();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut changed = false;
            {
                let settings = &mut app.desktop_settings;

                section(ui, theme, "Оформление", |ui| {
                    ui.label(
                        egui::RichText::new("Обои рабочего стола")
                            .color(theme.text_dim)
                            .size(11.0),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for wallpaper in Wallpaper::ALL {
                            let response = wallpaper_swatch(
                                ui,
                                theme,
                                wallpaper,
                                settings.wallpaper == wallpaper,
                            );
                            if response.clicked() {
                                settings.wallpaper = wallpaper;
                                changed = true;
                            }
                            response.on_hover_text(wallpaper.label());
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Акцентный цвет")
                            .color(theme.text_dim)
                            .size(11.0),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for (name, rgb) in ACCENTS {
                            let response = accent_swatch(ui, theme, rgb, settings.accent == rgb);
                            if response.clicked() {
                                settings.accent = rgb;
                                changed = true;
                            }
                            response.on_hover_text(name);
                        }
                        ui.add_space(4.0);
                        if ui
                            .color_edit_button_srgb(&mut settings.accent)
                            .on_hover_text("Свой цвет")
                            .changed()
                        {
                            changed = true;
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Масштаб интерфейса")
                                .color(theme.text_dim)
                                .size(11.0),
                        );
                        if ui
                            .add(
                                egui::Slider::new(
                                    &mut settings.ui_scale,
                                    MIN_UI_SCALE..=MAX_UI_SCALE,
                                )
                                .step_by(0.05)
                                .fixed_decimals(2)
                                .suffix("x"),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        if ui.small_button("100%").clicked() {
                            settings.ui_scale = 1.0;
                            changed = true;
                        }
                    });
                });

                section(ui, theme, "Рабочий стол", |ui| {
                    if ui
                        .checkbox(
                            &mut settings.show_desktop_icons,
                            "Показывать значки приложений",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    ui.add_enabled_ui(settings.show_desktop_icons, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Размер значков")
                                    .color(theme.text_dim)
                                    .size(11.0),
                            );
                            if ui
                                .add(
                                    egui::Slider::new(
                                        &mut settings.icon_scale,
                                        MIN_ICON_SCALE..=MAX_ICON_SCALE,
                                    )
                                    .step_by(0.05)
                                    .fixed_decimals(2)
                                    .suffix("x"),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                        });
                    });
                    if ui
                        .checkbox(
                            &mut settings.show_desktop_hints,
                            "Показывать приветствие и подсказки по центру",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                section(ui, theme, "Панель задач", |ui| {
                    if ui
                        .checkbox(&mut settings.show_clock, "Показывать часы")
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut settings.show_taskbar_metrics,
                            "Показывать AI / RAM / IPC",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut settings.show_taskbar_sys,
                            "Показывать состояние Wi-Fi и батареи",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut settings.show_voice_control,
                            "Показывать голосовой ввод и команды",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                section(ui, theme, "Окна", |ui| {
                    if ui
                        .checkbox(&mut settings.stagger_windows, "Смещать новые окна каскадом")
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut settings.remember_windows,
                            "Запоминать открытые окна между запусками",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut settings.open_dashboard_on_start,
                            "Открывать System Dashboard при запуске",
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });
            }

            if changed {
                app.desktop_settings_edited(ui.ctx());
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .button(
                        egui::RichText::new("\u{1f4be} Сохранить")
                            .color(theme.success)
                            .size(12.0),
                    )
                    .clicked()
                {
                    app.desktop_save_settings();
                }
                if app.settings_dirty() {
                    ui.label(
                        egui::RichText::new("\u{25cf} есть несохранённые изменения")
                            .color(theme.warning)
                            .size(11.0),
                    );
                } else if let Some(status) = &app.settings_status {
                    ui.label(
                        egui::RichText::new(status)
                            .color(theme.info)
                            .size(11.0)
                            .monospace(),
                    );
                }
            });
            ui.label(
                egui::RichText::new(format!(
                    "Файл настроек: {}",
                    desktop_settings::settings_path().display()
                ))
                .color(theme.muted)
                .size(10.0)
                .monospace(),
            );
            ui.label(
                egui::RichText::new(
                    "Несохранённые изменения записываются на диск автоматически при закрытии GUI.",
                )
                .color(theme.muted)
                .size(10.0),
            );

            if app.desktop_settings.remember_windows {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!(
                        "Сессия окон: {}",
                        desktop_settings::session_path().display()
                    ))
                    .color(theme.muted)
                    .size(10.0)
                    .monospace(),
                );
            }

            let settings: DesktopSettings = app.desktop_settings.clone();
            ui.add_space(8.0);
            ui.collapsing("Текущие значения (JSON)", |ui| {
                let json = serde_json::to_string_pretty(&settings).unwrap_or_default();
                ui.label(
                    egui::RichText::new(json)
                        .color(theme.text_dim)
                        .size(10.0)
                        .monospace(),
                );
            });
        });
}

/// Draw one wallpaper gradient swatch and return its click response.
fn wallpaper_swatch(
    ui: &mut egui::Ui,
    theme: &AiosTheme,
    wallpaper: Wallpaper,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(96.0, 52.0), egui::Sense::click());
    ui.painter()
        .add(egui::Shape::mesh(desktop_settings::gradient_mesh(
            rect, wallpaper,
        )));
    let stroke = if selected {
        egui::Stroke::new(2.0_f32, theme.accent)
    } else {
        egui::Stroke::new(1.0_f32, theme.border)
    };
    ui.painter()
        .rect_stroke(rect, 6.0, stroke, egui::StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        wallpaper.label(),
        egui::FontId::proportional(11.0),
        wallpaper.text_color(),
    );
    response
}

/// Draw one accent color circle and return its click response.
fn accent_swatch(
    ui: &mut egui::Ui,
    theme: &AiosTheme,
    rgb: [u8; 3],
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
    let color = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
    ui.painter().circle_filled(rect.center(), 9.0, color);
    if selected {
        ui.painter()
            .circle_stroke(rect.center(), 12.0, egui::Stroke::new(2.0_f32, theme.text));
    }
    response
}
