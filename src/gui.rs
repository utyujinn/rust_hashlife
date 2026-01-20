use crate::app::MyApp;
use crate::game;
use crate::gui::egui::*;
use crate::print;
use crate::utils;
use eframe::egui;
use std::io::{self, Write};

impl eframe::App for MyApp {
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    self.frame += 1;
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
          self.generation -= 1;
        }
        ui.label(self.generation.to_string());
        if ui.button("+").clicked() {
          self.generation += 1;
        }
      });
      for y in 0..self.height {
        for x in 0..self.width {
          ui.painter().rect_filled(
            Rect {
              min: Pos2 {
                x: (x * self.pixelsize) as f32,
                y: (y * self.pixelsize) as f32,
              },
              max: Pos2 {
                x: (x * self.pixelsize + self.pixelsize) as f32,
                y: (y * self.pixelsize + self.pixelsize) as f32,
              },
            },
            0,
            if self.cell[y][x] != 0 {
              Color32::from_rgb(0, 0, 0)
            } else {
              Color32::from_rgb(255, 255, 255)
            },
          );
        }
      }
    });

    egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
      ui.horizontal(|ui| {
        ui.heading(format!("current generation: {}", &self.generation));
        if ui.button(">").clicked() {
          self.pause = !self.pause;
        }
        ui.label("Period (1 to 60)");
        if ui
          .add(egui::TextEdit::singleline(&mut self.period_string).desired_width(50.0))
          .changed()
        {
          self.period = self.period_string.parse().unwrap_or(1).clamp(1, 60);
        }
        ui.label("step (1 to 1000)");
        if ui
          .add(egui::TextEdit::singleline(&mut self.step_string).desired_width(50.0))
          .changed()
        {
          self.step = self.step_string.parse().unwrap_or(1).clamp(1, 1000);
        }
        ui.label("pixelsize (1 to 100)");
        if ui
          .add(egui::TextEdit::singleline(&mut self.pixelsize_string).desired_width(50.0))
          .changed()
        {
          self.pixelsize = self.pixelsize_string.parse().unwrap_or(1).clamp(1, 100);
        }
        //let pos = egui::PointerState::press_origin(/* &PointerState */);
        //ui.label(format!("{}{}",pos[0],pos[1]));

        ui.label("Press Origin Test");

        // inputデータを参照
        if ctx.input(|i| i.pointer.primary_clicked()) {
          let pos = ctx.input(|i| i.pointer.interact_pos());
          if let Some(pos) = pos {
            ui.label(format!("{:.1}, {:.1}", pos.x, pos.y));
            if pos.y < (self.height * self.pixelsize) as f32
              && (pos.x < (self.width * self.pixelsize) as f32)
            {
              self.cell[(pos.y / (self.pixelsize as f32)) as usize]
                [(pos.x / (self.pixelsize as f32)) as usize] = 1;
            }
          }
        }
      });
    });

    /*
    egui::SidePanel::right("left_panel").resizable(true).default_width(200.00).show(ctx, |ui| {
        ui.heading(&self.config.title);
    });*/

    let mut out = io::stdout();

    if !self.pause && self.frame.is_multiple_of(self.period) {
      for _ in 0..self.step {
        self.generation += 1;
        game::update_cells(self.height, self.width, &mut self.cell);
      }
    }
    print::print_cells(
      &mut out,
      self.generation,
      self.height,
      self.width,
      &self.cell,
    );
    let _ = write!(out, "\x1b[{}A", self.height + 3);
    let _ = out.flush();

    //sleep(Duration::from_millis(self.period as u64));
    if self.generation % 100 == 0 && self.generation < 10000 {
      utils::save_cells(self.generation, self.height, self.width, &self.cell);
    }

    ctx.request_repaint();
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
  let _ = eframe::run_native(&title, options, Box::new(|_cc| Ok(Box::new(myapp))));
}
