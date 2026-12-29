mod aliev_panfilov;

#[cfg(not(target_arch = "wasm32"))]
use std::error::Error;
use eframe::egui;
use aliev_panfilov::{APConfig, APModel};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Stimulate,
    Ablate,
    Heal,
}

struct APUI {
    pub config: APConfig,
    pub model: APModel,
    image: egui::ColorImage,
    texture: Option<egui::TextureHandle>,
    pub running: bool,
    pub tool: Tool,
}

impl APUI {
    const DT: f32 = 0.08;
    const DX: f32 = 1.0;
    const SUBSTEPS: usize = 8;

    fn new() -> Self {
        let model = APModel::default();
        let image = egui::ColorImage::filled([model.width, model.height], egui::Color32::BLACK);

        Self {
            config: APConfig::default(),
            model,
            image,
            texture: None,
            running: true,
            tool: Tool::Stimulate,
        }
    }

    fn voltage_to_color(u: f32) -> egui::Color32 {
        let t = u.clamp(0.0, 1.0);
        let (r, g, b) = if t < 0.33 {
            let s = t / 0.33;
            (0.05, 0.08 + 0.72 * s, 0.25 + 0.75 * s)
        } else if t < 0.66 {
            let s = (t - 0.33) / 0.33;
            (s, 0.8 + 0.2 * s, 1.0 - s)
        } else {
            let s = (t - 0.66) / 0.34;
            (1.0, 1.0 - 0.85 * s, 0.0)
        };

        egui::Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
    }
}

impl eframe::App for APUI {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.running {
            for _ in 0..Self::SUBSTEPS {
                self.model.step(&self.config, Self::DT, Self::DX);
            }

            // Update reusable pixels
            for ((pixel, &u), &c) in self.image.pixels_mut().iter_mut().zip(&self.model.u).zip(&self.model.conduct) {
                *pixel = if c == 0.0 {
                    egui::Color32::WHITE
                } else {
                    Self::voltage_to_color(u)
                };
            }

            match &mut self.texture {
                Some(texture) => texture.set(self.image.clone(), egui::TextureOptions::LINEAR),
                None => {
                    self.texture = Some(ui.ctx().load_texture(
                        "ap_u", self.image.clone(), egui::TextureOptions::LINEAR,
                    ));
                }
            }

            ui.ctx().request_repaint();
        }

        // Control panel
        let controls_frame = egui::Frame::new()
            .fill(ui.style().visuals.panel_fill)
            .inner_margin(egui::Margin::symmetric(40, 12));
        egui::Panel::bottom("controls")
            .frame(controls_frame)
            .show(ui, |ui| {
                ui.allocate_ui(egui::vec2(ui.available_width(), 24.0), |ui| {
                    ui.columns(3, |columns| {
                        columns[0].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.radio_value(&mut self.tool, Tool::Stimulate, "Stimulate");
                        });
                        columns[1].with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                            ui.radio_value(&mut self.tool, Tool::Ablate, "Ablate");
                        });
                        columns[2].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.radio_value(&mut self.tool, Tool::Heal, "Heal");
                        });
                    });
                });
                
                ui.add_space(8.0);

                let btn_size = egui::vec2(180.0, 40.0);
                let pause_button = egui::Button::new(egui::RichText::new(
                    if self.running {"Pause"} else {"Resume"}
                ));
                let reset_button = egui::Button::new(egui::RichText::new("Reset"));
                let defibrillate_button = egui::Button::new(egui::RichText::new("Defibrillate").color(egui::Color32::WHITE))
                    .fill(egui::Color32::from_rgb(200, 40, 40));
                ui.allocate_ui(egui::vec2(ui.available_width(), 40.0), |ui| {
                    ui.columns(3, |columns| {
                        columns[0].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized(btn_size, reset_button).clicked() {
                                self.model.reset();
                            }
                        });
                        columns[1].with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                            if ui.add_sized(btn_size, defibrillate_button).clicked() {
                                self.model.defibrillate();
                            }
                        });
                        columns[2].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            if ui.add_sized(btn_size, pause_button).clicked() {
                                self.running = !self.running;
                            }
                        });
                    });
                });
                
            });

        // Load image into UI and detect click events
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(texture) = &self.texture {
                let available_size = ui.available_rect_before_wrap();
                let size = available_size.width().min(available_size.height());
                let rect = egui::Rect::from_center_size(available_size.center(), egui::vec2(size, size));
                
                let response = ui.put(
                    rect,
                    egui::Image::from_texture(texture)
                        .fit_to_exact_size(egui::vec2(size, size))
                        .sense(egui::Sense::click_and_drag()),
                );

                if response.is_pointer_button_down_on() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let rect = response.rect;
                        let nx = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let ny = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);

                        let cx = ((nx * (self.model.width - 1) as f32).round()) as usize;
                        let cy = ((ny * (self.model.height - 1) as f32).round()) as usize;

                        if self.tool == Tool::Stimulate {
                            self.model.stimulate(cy, cx, 6, 1.0);
                        } else if self.tool == Tool::Ablate {
                            self.model.ablate(cy, cx, 6);
                        } else if self.tool == Tool::Heal {
                            self.model.heal(cy, cx, 6);
                        }
                    }
                }
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn Error>> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Interactive Aliev-Panfilov Cardiac Model",
        options,
        Box::new(move |_| Ok(Box::new(APUI::new()))),
    )?;

    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async move {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Failed to find the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not a HtmlCanvasElement");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|_| Ok(Box::new(APUI::new()))),
            )
            .await;

        if let Err(e) = start_result {
            web_sys::console::error_1(&e);
        }
    });
}