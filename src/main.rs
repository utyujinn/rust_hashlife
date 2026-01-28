use std::env;
use std::fs::File;
use std::io::{self, BufReader};

mod app;
mod gui;
mod utils;

const HEIGHT: usize = 100;
const WIDTH: usize = 200;

const WINDOW_HEIGHT: i32 = 1080;
const WINDOW_WIDTH: i32 = 1920;

fn main() -> io::Result<()> {
  let args: Vec<String> = env::args().collect();

  let save_rle = args.iter().any(|a| a == "--save");

  let filtered_args: Vec<_> = args.iter().filter(|a| *a != "--save").collect();

  if filtered_args.len() > 2 {
    eprintln!("usage: {} [filename for init] [--save]", args[0]);
    return Ok(());
  }

  let (fp, filename) = if filtered_args.len() == 2 {
    (
      Some(BufReader::new(File::open(filtered_args[1])?)),
      Some(filtered_args[1].as_str()),
    )
  } else {
    (None, None)
  };

  let title = "gol_cpu";
  let fullscreen = true;
  let config = app::Config::new(title, WINDOW_HEIGHT, WINDOW_WIDTH, fullscreen);

  let mut myapp = app::MyApp::new(config, HEIGHT, WIDTH);
  myapp.save_rle = save_rle;

  app::init_cells(&mut myapp, fp, filename);

  gui::make_window(myapp);

  Ok(())
}
