use eframe::egui;

struct Config {
    title: String,
    window_width: u32,
    window_height: u32,
    fullscreen: bool,
}

struct MyApp {
  config: Config,
  counter: i32,
}

impl MyApp {
    fn new(config: Config) -> Self {
        Self {config:config,counter:100}
    }
}

impl eframe::App for MyApp {
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    egui::CentralPanel::default().show(ctx, |ui| {
      ui.heading(&self.config.title);
      ui.separator();

      ui.label(format!(
        "Window size: {} x {}",
        self.config.window_width, self.config.window_height
      ));
        
      ui.label(format!("Fullscreen: {}", self.config.fullscreen));
        ui.horizontal(|ui| {
          if ui.button("−").clicked() {
            self.counter -= 1;
          }
          ui.label(self.counter.to_string());
          if ui.button("+").clicked() {
            self.counter += 1;
          }
        });
      });
    }
}

pub fn make_window() {
    let mut options = eframe::NativeOptions::default();
    options.viewport.inner_size = Some(egui::vec2(
      720 as f32,
      1080 as f32,
    ));
    options.viewport.fullscreen = Some(true);

    let title = "gol_cpu";

    let config = Config {title:"gol_cpu".to_string(), window_width:1080,window_height:720,fullscreen:true};

    eframe::run_native(
        &title,
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::new(config)))),
    );
}
