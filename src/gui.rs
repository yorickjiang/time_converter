//! egui front-end for GNSS time conversion.

use std::collections::HashMap;

use eframe::egui::{
    self, Align2, Button, CentralPanel, Color32, FontId, Grid, Key, RichText, Sense, Shape, TextEdit, Ui,
    ViewportBuilder, ViewportCommand, Window,
};
use eframe::{App, Frame, NativeOptions, icon_data};

use crate::basis::date_time::{Time, TimeSys};
use crate::basis::error::Result;
use crate::convert::{self, TimeForm};

const FONT_SIZE: f32 = 16.0;
const WINDOW_SIZE: [f32; 2] = [800.0, 600.0];
const MIN_WINDOW_SIZE: [f32; 2] = [640.0, 560.0];

/// Run the native converter window.
pub fn run() -> eframe::Result {
    let icon = icon_data::from_png_bytes(include_bytes!("../resources/time.png"))
        .map_err(|e| eframe::Error::AppCreation(e.into()))?;
    let viewport = ViewportBuilder::default()
        .with_title("GNSS时间转换工具")
        .with_inner_size(WINDOW_SIZE)
        .with_min_inner_size(MIN_WINDOW_SIZE)
        .with_icon(icon);
    let options = NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "TimeConverter",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Light);
            cc.egui_ctx.all_styles_mut(|style| {
                style.override_font_id = Some(FontId::proportional(FONT_SIZE));
                style.spacing.item_spacing = egui::vec2(16.0, 16.0);
            });
            Ok(Box::new(ConverterApp::new()))
        }),
    )
}

struct ConverterApp {
    current: TimeSys,
    fields: HashMap<(TimeSys, TimeForm), String>,
    cache: HashMap<(TimeSys, TimeForm), String>,
    error: Option<String>,
}

impl ConverterApp {
    /// Time systems shown as tabs.
    const GUI_SYSTEMS: &[TimeSys] = &[
        TimeSys::TAI,
        TimeSys::TT,
        TimeSys::UTC,
        TimeSys::GPST,
        TimeSys::GLONASST,
        TimeSys::BDT,
        TimeSys::GST,
    ];

    fn new() -> Self {
        let mut fields = HashMap::new();
        let mut cache = HashMap::new();

        for &sys in Self::GUI_SYSTEMS {
            for &form in convert::forms_for(sys) {
                fields.insert((sys, form), String::new());
                cache.insert((sys, form), String::new());
            }
        }

        Self {
            current: TimeSys::UTC,
            fields,
            cache,
            error: None,
        }
    }

    fn try_convert(&mut self) -> Result<()> {
        let sys = self.current;
        let mut changed = None;

        for &form in convert::forms_for(sys) {
            let text = self.fields.get(&(sys, form)).cloned().unwrap_or_default();
            let cached = self.cache.get(&(sys, form)).cloned().unwrap_or_default();

            if text != cached {
                changed = Some((form, text));
                break;
            }
        }

        let time = match changed {
            Some((form, text)) => convert::parse_field(sys, form, &text)?,
            None => Time::now(TimeSys::UTC)?,
        };

        for &sys in Self::GUI_SYSTEMS {
            let t = time.converted(sys);

            for &form in convert::forms_for(sys) {
                let text = convert::format_field(t, form)?;
                self.fields.insert((sys, form), text.clone());
                self.cache.insert((sys, form), text);
            }
        }

        Ok(())
    }

    fn show_tabs(&mut self, ui: &mut Ui) {
        const GAP: f32 = 8.0;
        const PADDING_X: f32 = 16.0;
        const TAB_BLUE: Color32 = Color32::from_rgb(0x1E, 0x90, 0xFF);

        let font = FontId::proportional(FONT_SIZE);
        let mut row_width = GAP * (Self::GUI_SYSTEMS.len() as f32 - 1.0);

        for &sys in Self::GUI_SYSTEMS {
            let text_width = ui.ctx().fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(sys.as_str().to_owned(), font.clone(), Color32::WHITE)
                    .size()
                    .x
            });
            row_width += text_width + PADDING_X * 2.0;
        }

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            ui.spacing_mut().button_padding.x = PADDING_X;
            ui.add_space((ui.available_width() - row_width).max(0.0) / 2.0);

            for &sys in Self::GUI_SYSTEMS {
                let selected = self.current == sys;
                let mut label = RichText::new(sys.as_str()).strong();

                if selected {
                    label = label.color(Color32::WHITE);
                }

                let mut button = Button::new(label).min_size(egui::vec2(0.0, 32.0));

                if selected {
                    button = button.fill(TAB_BLUE);
                }

                if ui.add(button).clicked() {
                    self.current = sys;
                }
            }
        });
    }

    fn show_fields(&mut self, ui: &mut Ui) {
        let sys = self.current;
        let fill = Color32::from_gray(236);

        egui::Frame::group(ui.style().as_ref())
            .fill(fill)
            .inner_margin(egui::Margin::symmetric(32, 24))
            .outer_margin(egui::Margin::symmetric(40, 0))
            .show(ui, |ui| {
                Grid::new("time_fields")
                    .num_columns(2)
                    .spacing([16.0, 32.0])
                    .min_col_width(160.0)
                    .show(ui, |ui| {
                        for &form in convert::forms_for(sys) {
                            ui.label(form.label());
                            let text = self.fields.entry((sys, form)).or_default();
                            ui.add(
                                TextEdit::singleline(text)
                                    .hint_text(form.hint())
                                    .desired_width(ui.available_width())
                                    .margin(egui::vec2(16.0, 8.0)),
                            );
                            ui.end_row();
                        }
                    });
            });
    }

    fn show_buttons(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 272.0).max(0.0) / 2.0);

            if ui.add_sized(egui::vec2(120.0, 40.0), Button::new("转换")).clicked()
                || ui.input(|input| input.key_pressed(Key::Enter))
            {
                match self.try_convert() {
                    Ok(()) => self.error = None,
                    Err(_) => self.error = Some("输入的时间错误!".to_owned()),
                }
            }

            ui.add_space(32.0);

            if ui.add_sized(egui::vec2(120.0, 40.0), Button::new("关闭")).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });
    }

    fn show_error(&mut self, ui: &mut Ui) {
        let Some(message) = self.error.clone() else {
            return;
        };

        Window::new("ERROR")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(8.0);
                    paint_error_icon(ui);
                    ui.add_space(16.0);
                    ui.label(RichText::new(message).strong());
                    ui.add_space(16.0);

                    if ui.add(Button::new("确定").min_size(egui::vec2(72.0, 36.0))).clicked() {
                        self.error = None;
                    }

                    ui.add_space(8.0);
                });
            });
    }
}

fn paint_error_icon(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(56.0, 48.0), Sense::empty());
    let tri = rect.shrink(1.0);

    ui.painter().add(Shape::convex_polygon(
        vec![tri.center_top(), tri.right_bottom(), tri.left_bottom()],
        Color32::from_rgb(0xF5, 0xB4, 0x00),
        (2.0, Color32::from_rgb(0xC4, 0x84, 0x00)),
    ));
    ui.painter().text(
        rect.center() + egui::vec2(0.0, 4.0),
        Align2::CENTER_CENTER,
        "!",
        FontId::proportional(FONT_SIZE * 2.0),
        Color32::from_rgb(0x3A, 0x2A, 0x00),
    );
}

impl App for ConverterApp {
    fn ui(&mut self, ui: &mut Ui, _: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.add_space(18.0);
            self.show_tabs(ui);
            ui.add_space(24.0);
            self.show_fields(ui);
            ui.add_space((ui.available_height() - 72.0).max(0.0));
            self.show_buttons(ui);
        });

        self.show_error(ui);
    }
}
