mod models;

use eframe::egui;
use models::SkyMap;

struct CelestialApp {
    skymap: SkyMap,
    selected_index: Option<usize>,
    calc_method: String,
    background_stars: Vec<(f32, f32, f32)>,
    show_hint: bool,
    last_screen_size: (f32, f32),
}

impl CelestialApp {
    fn new() -> Self {
        let mut skymap = SkyMap::new();
        skymap.init_objects();

        let mut app = CelestialApp {
            skymap,
            selected_index: None,
            calc_method: String::new(),
            background_stars: Vec::new(),
            show_hint: true,
            last_screen_size: (0.0, 0.0),
        };
        app.generate_background_stars(1200.0, 700.0);
        app
    }

    fn generate_background_stars(&mut self, width: f32, height: f32) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        let mut rng = SimpleRng::new(seed);
        self.background_stars.clear();
        for _ in 0..800 {
            let x = rng.next_f32() * width;
            let y = rng.next_f32() * height;
            let size = rng.next_f32() * 1.5 + 0.5;
            self.background_stars.push((x, y, size));
        }
    }

    fn draw_star_field(&self, ui: &mut egui::Ui, rect: egui::Rect) {
        let painter = ui.painter();

        painter.rect_filled(
            rect,
            egui::Rounding::ZERO,
            egui::Color32::from_rgb(5, 5, 20),
        );

        for (x, y, size) in &self.background_stars {
            let brightness = 0.05 + rng_next_f32(*x as u64) * 0.2;
            let gray = (255.0 * brightness) as u8;
            painter.circle_filled(
                egui::pos2(rect.left() + *x, rect.top() + *y),
                *size / 2.0,
                egui::Color32::from_rgb(gray, gray, (gray as f32 * 0.9) as u8),
            );
        }

        let width = rect.width();
        let height = rect.height();

        let grid_color = egui::Color32::from_rgba_premultiplied(40, 40, 80, 100);
        for ra in (0..=24).step_by(2) {
            let x = rect.left() + width * ra as f32 / 24.0;
            painter.line_segment(
                [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                egui::Stroke::new(0.5, grid_color),
            );
        }

        for dec in (-90..=90).step_by(30) {
            let y = rect.top() + height * (90.0 - dec as f32) / 180.0;
            painter.line_segment(
                [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                egui::Stroke::new(0.5, grid_color),
            );
        }

        let text_color = egui::Color32::from_rgba_premultiplied(100, 100, 150, 200);
        for ra in (0..=24).step_by(2) {
            if ra != 0 {
                let x = rect.left() + width * ra as f32 / 24.0;
                painter.text(
                    egui::pos2(x + 4.0, rect.top() + 4.0),
                    egui::Align2::LEFT_TOP,
                    format!("{}h", ra),
                    egui::FontId::proportional(11.0),
                    text_color,
                );
            }
        }

        for dec in (-90..=90).step_by(30) {
            let y = rect.top() + height * (90.0 - dec as f32) / 180.0;
            painter.text(
                egui::pos2(rect.left() + 4.0, y + 4.0),
                egui::Align2::LEFT_TOP,
                format!("{} deg", dec),
                egui::FontId::proportional(11.0),
                text_color,
            );
        }

        let width_f = width as f64;
        let height_f = height as f64;

        for (i, obj) in self.skymap.objects.iter().enumerate() {
            let (x, y) = obj.get_screen_coordinates(width_f, height_f);
            let x_f = rect.left() + x as f32;
            let y_f = rect.top() + y as f32;
            let is_selected = Some(i) == self.selected_index;

            let magnitude = obj.apparent_magnitude();
            let size = ((10.0 - magnitude) as f32).max(3.0).min(15.0);
            let color = obj.color();
            let egui_color = egui::Color32::from_rgba_unmultiplied(
                (color[0] * 255.0) as u8,
                (color[1] * 255.0) as u8,
                (color[2] * 255.0) as u8,
                255,
            );

            if is_selected {
                painter.circle_stroke(
                    egui::pos2(x_f, y_f),
                    size / 2.0 + 4.0,
                    egui::Stroke::new(2.0, egui::Color32::WHITE),
                );
                painter.text(
                    egui::pos2(x_f, y_f - size / 2.0 - 8.0),
                    egui::Align2::CENTER_BOTTOM,
                    obj.name(),
                    egui::FontId::proportional(13.0),
                    egui::Color32::WHITE,
                );
            }

            painter.circle_filled(egui::pos2(x_f, y_f), size / 2.0, egui_color);
        }
    }
}

fn rng_next_f32(seed: u64) -> f32 {
    let state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    state as f32 / u64::MAX as f32
}

impl eframe::App for CelestialApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let screen_rect = ctx.screen_rect();

        if (self.background_stars.is_empty()
            || (screen_rect.width(), screen_rect.height()) != self.last_screen_size)
            && screen_rect.width() > 0.0
            && screen_rect.height() > 0.0
        {
            self.generate_background_stars(screen_rect.width(), screen_rect.height());
            self.last_screen_size = (screen_rect.width(), screen_rect.height());
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let star_field_rect = ui.max_rect();

                let response = ui
                    .allocate_painter(star_field_rect.size().into(), egui::Sense::click())
                    .0;

                self.draw_star_field(ui, star_field_rect);

                if let Some(pointer) = response.interact_pointer_pos() {
                    let width = star_field_rect.width() as f64;
                    let height = star_field_rect.height() as f64;

                    if let Some(idx) = self.skymap.find_nearest(
                        pointer.x as f64,
                        pointer.y as f64,
                        width,
                        height,
                        20.0,
                    ) {
                        if self.selected_index != Some(idx) {
                            self.selected_index = Some(idx);
                            if let Some(obj) = self.skymap.objects.get(idx) {
                                if let Some(star) = obj.as_star() {
                                    self.calc_method = if star.parallax > 0.0 {
                                        "Parallax".to_string()
                                    } else {
                                        "Spectroscopic".to_string()
                                    };
                                } else {
                                    self.calc_method = "Redshift".to_string();
                                }
                            }
                        }
                    }
                }

                if let Some(idx) = self.selected_index {
                    let obj = &self.skymap.objects[idx];
                    let box_width = 400.0;
                    let box_height = 480.0;
                    let margin = 20.0;

                    let box_x = screen_rect.right() - box_width - margin;
                    let box_y = margin;

                    let box_rect = egui::Rect::from_min_size(
                        egui::pos2(box_x, box_y),
                        egui::vec2(box_width, box_height),
                    );

                    let painter = ui.painter();
                    painter.rect_filled(
                        box_rect.expand(4.0),
                        egui::Rounding::same(8.0),
                        egui::Color32::from_rgba_premultiplied(10, 20, 50, 240),
                    );
                    painter.rect_stroke(
                        box_rect.expand(4.0),
                        egui::Rounding::same(8.0),
                        egui::Stroke::new(
                            2.0,
                            egui::Color32::from_rgba_premultiplied(100, 150, 255, 200),
                        ),
                    );

                    let close_btn_rect = egui::Rect::from_min_size(
                        egui::pos2(box_rect.right() - 30.0, box_rect.top() + 5.0),
                        egui::vec2(25.0, 25.0),
                    );

                    let close_response = ui.interact(
                        close_btn_rect,
                        egui::Id::new("close_btn"),
                        egui::Sense::click(),
                    );
                    if close_response.clicked() {
                        self.selected_index = None;
                    }
                    let close_color = if close_response.hovered() {
                        egui::Color32::from_rgba_premultiplied(255, 100, 100, 255)
                    } else {
                        egui::Color32::from_rgba_premultiplied(200, 200, 220, 255)
                    };
                    painter.line_segment(
                        [
                            egui::pos2(close_btn_rect.left() + 6.0, close_btn_rect.top() + 6.0),
                            egui::pos2(close_btn_rect.right() - 6.0, close_btn_rect.bottom() - 6.0),
                        ],
                        egui::Stroke::new(2.0, close_color),
                    );
                    painter.line_segment(
                        [
                            egui::pos2(close_btn_rect.right() - 6.0, close_btn_rect.top() + 6.0),
                            egui::pos2(close_btn_rect.left() + 6.0, close_btn_rect.bottom() - 6.0),
                        ],
                        egui::Stroke::new(2.0, close_color),
                    );

                    ui.push_id(egui::Id::new("info_panel"), |ui| {
                        let text_area = box_rect.shrink(15.0);
                        ui.allocate_ui_at_rect(text_area, |ui| {
                            ui.label(
                                egui::RichText::new(obj.name()).size(20.0).color(
                                    egui::Color32::from_rgba_premultiplied(200, 220, 255, 255),
                                ),
                            );
                            ui.add_space(8.0);

                            ui.label(
                                egui::RichText::new("------------------------------------").color(
                                    egui::Color32::from_rgba_premultiplied(80, 120, 180, 150),
                                ),
                            );
                            ui.add_space(8.0);

                            let info_string = obj.info();
                            let info_lines: Vec<&str> = info_string.lines().collect();
                            for line in info_lines.iter().take(8) {
                                ui.label(egui::RichText::new(*line).size(14.0).color(
                                    egui::Color32::from_rgba_premultiplied(200, 210, 230, 255),
                                ));
                            }

                            ui.add_space(16.0);
                            ui.label(
                                egui::RichText::new("Calculation Method").size(16.0).color(
                                    egui::Color32::from_rgba_premultiplied(150, 170, 220, 255),
                                ),
                            );
                            ui.add_space(5.0);

                            if let Some(star) = obj.as_star() {
                                if star.parallax > 0.0 {
                                    let selected = self.calc_method == "Parallax";
                                    if ui.radio(selected, "Parallax").clicked() {
                                        self.calc_method = "Parallax".to_string();
                                    }
                                }
                                let selected = self.calc_method == "Spectroscopic";
                                if ui.radio(selected, "Spectroscopic Parallax").clicked() {
                                    self.calc_method = "Spectroscopic".to_string();
                                }
                            } else {
                                let selected = self.calc_method == "Redshift";
                                if ui.radio(selected, "Redshift Method").clicked() {
                                    self.calc_method = "Redshift".to_string();
                                }
                            }

                            ui.add_space(16.0);
                            ui.label(
                                egui::RichText::new("------------------------------------").color(
                                    egui::Color32::from_rgba_premultiplied(80, 120, 180, 150),
                                ),
                            );
                            ui.add_space(8.0);

                            if let Some(star) = obj.as_star() {
                                if self.calc_method == "Parallax" && star.parallax > 0.0 {
                                    ui.label(
                                        egui::RichText::new("Formula: d = 1 / p").size(14.0).color(
                                            egui::Color32::from_rgba_premultiplied(
                                                150, 200, 255, 255,
                                            ),
                                        ),
                                    );
                                    ui.add_space(6.0);
                                    let p = star.parallax;
                                    let d_pc = 1.0 / p;
                                    ui.label(
                                        egui::RichText::new(format!("d = 1 / {:.4}", p))
                                            .size(14.0)
                                            .color(egui::Color32::from_rgba_premultiplied(
                                                180, 200, 230, 255,
                                            )),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("d = {:.2} parsecs", d_pc))
                                            .size(14.0)
                                            .color(egui::Color32::from_rgba_premultiplied(
                                                180, 200, 230, 255,
                                            )),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "= {:.2} light years",
                                            star.calc_parallax_distance()
                                        ))
                                        .size(16.0)
                                        .color(
                                            egui::Color32::from_rgba_premultiplied(
                                                200, 220, 255, 255,
                                            ),
                                        ),
                                    );
                                } else {
                                    ui.label(
                                        egui::RichText::new("Formula: d = 10^((m-M+5)/5)")
                                            .size(14.0)
                                            .color(egui::Color32::from_rgba_premultiplied(
                                                150, 200, 255, 255,
                                            )),
                                    );
                                    ui.add_space(6.0);
                                    let m = star.apparent_magnitude;
                                    let abs_mag = star.absolute_magnitude;
                                    let d_pc = 10.0_f64.powf((m - abs_mag + 5.0) / 5.0);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "m = {:.2}, M = {:.2}",
                                            m, abs_mag
                                        ))
                                        .size(14.0)
                                        .color(
                                            egui::Color32::from_rgba_premultiplied(
                                                180, 200, 230, 255,
                                            ),
                                        ),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!("d = {:.2} parsecs", d_pc))
                                            .size(14.0)
                                            .color(egui::Color32::from_rgba_premultiplied(
                                                180, 200, 230, 255,
                                            )),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "= {:.2} light years",
                                            d_pc * 3.26
                                        ))
                                        .size(16.0)
                                        .color(
                                            egui::Color32::from_rgba_premultiplied(
                                                200, 220, 255, 255,
                                            ),
                                        ),
                                    );
                                }
                            } else if let Some(galaxy) = obj.as_galaxy() {
                                ui.label(
                                    egui::RichText::new("Formula: d = (c x z) / H0")
                                        .size(14.0)
                                        .color(egui::Color32::from_rgba_premultiplied(
                                            150, 200, 255, 255,
                                        )),
                                );
                                ui.add_space(6.0);
                                let z = galaxy.redshift;
                                let v = 299792.458 * z;
                                let d_mpc = v / 70.0;
                                ui.label(
                                    egui::RichText::new(format!("z = {:.6}", z))
                                        .size(14.0)
                                        .color(egui::Color32::from_rgba_premultiplied(
                                            180, 200, 230, 255,
                                        )),
                                );
                                ui.label(
                                    egui::RichText::new(format!("v = {:.2} km/s", v))
                                        .size(14.0)
                                        .color(egui::Color32::from_rgba_premultiplied(
                                            180, 200, 230, 255,
                                        )),
                                );
                                ui.label(
                                    egui::RichText::new(format!("d = {:.2} Mpc", d_mpc))
                                        .size(14.0)
                                        .color(egui::Color32::from_rgba_premultiplied(
                                            180, 200, 230, 255,
                                        )),
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "= {:.2} million light years",
                                        galaxy.calc_redshift_distance()
                                    ))
                                    .size(16.0)
                                    .color(
                                        egui::Color32::from_rgba_premultiplied(200, 220, 255, 255),
                                    ),
                                );
                            }
                        });
                    });
                } else if self.show_hint {
                    let box_width = 380.0;
                    let box_height = 80.0;
                    let box_rect = egui::Rect::from_center_size(
                        screen_rect.center(),
                        egui::vec2(box_width, box_height),
                    );

                    let painter = ui.painter();
                    painter.rect_filled(
                        box_rect.expand(4.0),
                        egui::Rounding::same(8.0),
                        egui::Color32::from_rgba_premultiplied(10, 20, 50, 240),
                    );
                    painter.rect_stroke(
                        box_rect.expand(4.0),
                        egui::Rounding::same(8.0),
                        egui::Stroke::new(
                            2.0,
                            egui::Color32::from_rgba_premultiplied(100, 150, 255, 200),
                        ),
                    );

                    let close_btn_rect = egui::Rect::from_min_size(
                        egui::pos2(box_rect.right() - 35.0, box_rect.top() + 8.0),
                        egui::vec2(25.0, 25.0),
                    );

                    let close_response = ui.interact(
                        close_btn_rect,
                        egui::Id::new("hint_close_btn"),
                        egui::Sense::click(),
                    );
                    if close_response.clicked() {
                        self.show_hint = false;
                    }
                    let close_color = if close_response.hovered() {
                        egui::Color32::from_rgba_premultiplied(255, 100, 100, 255)
                    } else {
                        egui::Color32::from_rgba_premultiplied(200, 200, 220, 255)
                    };
                    painter.line_segment(
                        [
                            egui::pos2(close_btn_rect.left() + 6.0, close_btn_rect.top() + 6.0),
                            egui::pos2(close_btn_rect.right() - 6.0, close_btn_rect.bottom() - 6.0),
                        ],
                        egui::Stroke::new(2.0, close_color),
                    );
                    painter.line_segment(
                        [
                            egui::pos2(close_btn_rect.right() - 6.0, close_btn_rect.top() + 6.0),
                            egui::pos2(close_btn_rect.left() + 6.0, close_btn_rect.bottom() - 6.0),
                        ],
                        egui::Stroke::new(2.0, close_color),
                    );

                    painter.text(
                        egui::pos2(box_rect.center().x, box_rect.center().y),
                        egui::Align2::CENTER_CENTER,
                        "Click on a star or galaxy to see details",
                        egui::FontId::proportional(15.0),
                        egui::Color32::from_rgba_premultiplied(180, 200, 230, 255),
                    );
                }
            });
    }
}

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        SimpleRng { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.state
    }

    fn next_f32(&mut self) -> f32 {
        self.next_u64() as f32 / u64::MAX as f32
    }
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_fullscreen(true),
        ..Default::default()
    };

    eframe::run_native(
        "Celestial Distance Calculator",
        options,
        Box::new(|_cc| Ok(Box::new(CelestialApp::new()))),
    )
    .expect("failed to run app");
}
