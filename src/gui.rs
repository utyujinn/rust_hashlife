use eframe::egui;
use crate::app::MyApp;

impl eframe::App for MyApp {
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    egui::CentralPanel::default().show(ctx, |ui| {
      ui.heading(&self.config.title);
      ui.separator();

      ui.label(format!(
        "Window size: {} x {}",
        self.config.window_width, self.config.window_height
      ));

      let mut counter=1;
        
      ui.label(format!("Fullscreen: {}", self.config.fullscreen));
        ui.horizontal(|ui| {
          if ui.button("−").clicked() {
            counter -= 1;
          }
          ui.label(counter.to_string());
          if ui.button("+").clicked() {
            counter += 1;
          }
        });
      });
    }
}

pub fn make_window(myapp: MyApp) {
    let mut options = eframe::NativeOptions::default();
    options.viewport.inner_size = Some(egui::vec2(
      myapp.config.window_height as f32,
      myapp.config.window_width as f32,
    ));
    options.viewport.fullscreen = Some(myapp.config.fullscreen);
    let title = myapp.config.title.clone();
    eframe::run_native(
        &title,
        options,
        Box::new(|_cc| Ok(Box::new(myapp))),
    );
}
