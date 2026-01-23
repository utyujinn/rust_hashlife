use std::env;
use std::fs::File;
use std::io::{self, BufReader};

mod app;
mod gui;
mod utils;

const HEIGHT: usize = 10;
const WIDTH: usize = 20;

const WINDOW_HEIGHT: i32 = 1080;
const WINDOW_WIDTH: i32 = 1920;

fn main() -> io::Result<()> {
  let args: Vec<String> = env::args().collect();

  if args.len() > 2 {
    eprintln!("usage: {} [filename for init]", args[0]);
    return Ok(());
  }

  let (fp, filename) = if args.len() == 2 {
    (
      Some(BufReader::new(File::open(&args[1])?)),
      Some(args[1].as_str()),
    )
  } else {
    (None, None)
  };

  let generation: i32 = 0;

  let title = "gol_cpu";
  let fullscreen = true;
  let config = app::Config::new(title, WINDOW_HEIGHT, WINDOW_WIDTH, fullscreen);

  let mut myapp = app::MyApp::new(config, generation, HEIGHT, WIDTH);

  app::init_cells(&mut myapp, fp, filename);

  gui::make_window(myapp);

  Ok(())
}
