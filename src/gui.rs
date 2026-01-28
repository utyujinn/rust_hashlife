use crate::app::MyApp;
use crate::gui::egui::*;
use crate::utils;
use eframe::egui;

impl eframe::App for MyApp {
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    self.frame += 1;

    // 画面サイズを取得してviewportを更新
    let screen = ctx.content_rect();
    self.viewport.width_px = screen.width() as usize;
    self.viewport.height_px = screen.height() as usize;

    egui::CentralPanel::default().show(ctx, |ui| {
      let tile_size = self.viewport.tile_size();
      let tiles_x = self.viewport.tiles_x();
      let tiles_y = self.viewport.tiles_y();
      let target_level = self.viewport.target_level();

      // セルを描画
      for ty in 0..tiles_y {
        for tx in 0..tiles_x {
          let (world_x, world_y) = self.viewport.tile_to_world(tx, ty);

          // 元のコードは get(y, x) の順で呼んでいたので合わせる
          let density = self.hl.get_density_at(world_y, world_x, target_level);
          let gray = (255.0 * (1.0 - density)) as u8;
          let color = Color32::from_rgb(gray, gray, gray);

          ui.painter().rect_filled(
            Rect {
              min: Pos2 {
                x: (tx * tile_size) as f32,
                y: (ty * tile_size) as f32,
              },
              max: Pos2 {
                x: ((tx + 1) * tile_size) as f32,
                y: ((ty + 1) * tile_size) as f32,
              },
            },
            0.0,
            color,
          );
        }
      }

      // グリッド線を描画（ズームイン時のみ）
      if self.viewport.zoom_k >= 0 {
        let (min_x, max_x, min_y, max_y) = self.viewport.visible_world_range();
        let screen_height = self.viewport.height_px as f32;
        let screen_width = self.viewport.width_px as f32;

        // 通常の線の色（薄いグレー）
        let thin_color = Color32::from_rgba_unmultiplied(128, 128, 128, 60);
        // 10セルごとの線の色（少し濃いグレー）
        let thick_color = Color32::from_rgba_unmultiplied(128, 128, 128, 120);
        // 原点の線の色（赤っぽい色で目立たせる）
        let axis_color = Color32::from_rgba_unmultiplied(200, 80, 80, 180);

        // 垂直線（x座標が一定）
        for x in min_x..=max_x {
          let (screen_x, _) = self.viewport.world_to_screen(x, 0);
          let stroke = if x == 0 {
            Stroke::new(2.5, axis_color)
          } else if x % 30 == 0 {
            Stroke::new(1.5, thick_color)
          } else {
            Stroke::new(0.5, thin_color)
          };
          ui.painter().line_segment(
            [Pos2::new(screen_x, 0.0), Pos2::new(screen_x, screen_height)],
            stroke,
          );
        }

        // 水平線（y座標が一定）- セルの下端に配置
        let tile_size_f = tile_size as f32;
        for y in min_y..=max_y {
          let (_, screen_y) = self.viewport.world_to_screen(0, y);
          // セルの下端に線を引く（screen_yはセルの上端なのでtile_sizeを足す）
          let line_y = screen_y + tile_size_f;
          let stroke = if y == 0 {
            Stroke::new(2.5, axis_color)
          } else if y % 30 == 0 {
            Stroke::new(1.5, thick_color)
          } else {
            Stroke::new(0.5, thin_color)
          };
          ui.painter().line_segment(
            [Pos2::new(0.0, line_y), Pos2::new(screen_width, line_y)],
            stroke,
          );
        }
      }
    });

    // マウスホイールでズーム
    ctx.input(|i| {
      let scroll = i.raw_scroll_delta.y;
      if scroll > 0.0 {
        self.viewport.zoom_in();
      } else if scroll < 0.0 {
        self.viewport.zoom_out();
      }
    });

    // キーボードでパン（WASD）
    ctx.input(|i| {
      let pan_speed = 10.0;
      if i.key_down(egui::Key::W) || i.key_down(egui::Key::ArrowUp) {
        self.viewport.pan(0.0, pan_speed);
      }
      if i.key_down(egui::Key::S) || i.key_down(egui::Key::ArrowDown) {
        self.viewport.pan(0.0, -pan_speed);
      }
      if i.key_down(egui::Key::A) || i.key_down(egui::Key::ArrowLeft) {
        self.viewport.pan(-pan_speed, 0.0);
      }
      if i.key_down(egui::Key::D) || i.key_down(egui::Key::ArrowRight) {
        self.viewport.pan(pan_speed, 0.0);
      }
    });

    egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
      ui.horizontal(|ui| {
        ui.heading(format!("Gen: {}", &self.hl.get_generation()));
        ui.separator();

        if ui.button(if self.pause { "▶" } else { "⏸" }).clicked() {
          self.pause = !self.pause;
        }

        ui.label("Period:");
        if ui
          .add(egui::TextEdit::singleline(&mut self.period_string).desired_width(40.0))
          .changed()
        {
          self.period = self.period_string.parse().unwrap_or(1).clamp(1, 60);
        }

        ui.label("Step:");
        if ui
          .add(egui::TextEdit::singleline(&mut self.step_string).desired_width(40.0))
          .changed()
        {
          self.step = self.step_string.parse().unwrap_or(1).clamp(1, 100000000);
        }

        ui.separator();

        // ズーム操作
        if ui.button("-").clicked() {
          self.viewport.zoom_out();
        }
        ui.label(format!("Zoom: 2^{}", self.viewport.zoom_k));
        if ui.button("+").clicked() {
          self.viewport.zoom_in();
        }

        ui.separator();
        ui.label(format!(
          "Center: ({:.0}, {:.0})",
          self.viewport.center_x, self.viewport.center_y
        ));

        // マウス座標を表示
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
          let (world_x, world_y) = self.viewport.screen_to_world(pos.x, pos.y);
          ui.separator();
          ui.label(format!("Mouse: ({}, {})", world_x, world_y));
        }
      });
    });

    if !self.pause && self.frame.is_multiple_of(self.period) {
      self.hl.next_n_generation(self.step);
    }

    if self.hl.get_generation().is_multiple_of(100) && self.hl.get_generation() < 10000 {
      utils::save_cells(self.hl.get_generation(), self.height, self.width, &self.hl);
    }

    if self.save_rle {
      let rle_filename = format!("rle_out/gen{:>06}.rle", self.hl.get_generation());
      if let Err(e) = utils::save_as_rle(&self.hl, &rle_filename) {
        eprintln!("Failed to save RLE: {}", e);
      }
    }

    ctx.request_repaint();
  }
}

pub fn make_window(myapp: MyApp) {
  let mut options = eframe::NativeOptions::default();
  options.viewport.inner_size = Some(egui::vec2(
    myapp.config.window_width as f32,
    myapp.config.window_height as f32,
  ));
  options.viewport.fullscreen = Some(myapp.config.fullscreen);
  let title = myapp.config.title.clone();
  let _ = eframe::run_native(&title, options, Box::new(|_cc| Ok(Box::new(myapp))));
}
