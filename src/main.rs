use std::env;
use std::fs::File;
use std::io::{self, BufReader}; //,Write};
//use std::thread::sleep;
//use std::time::Duration;

mod app;
mod game;
mod gui;
mod initialize;
mod print;
mod utils;

const HEIGHT: usize = 40;
const WIDTH: usize = 70;

const WINDOW_HEIGHT: i32 = 720;
const WINDOW_WIDTH: i32 = 1080;

fn main() -> io::Result<()> {
  let args: Vec<String> = env::args().collect();

  if args.len() > 2 {
    eprintln!("usage: {} [filename for init]", args[0]);
    return Ok(());
  }

  let fp = if args.len() == 2 {
    Some(BufReader::new(File::open(&args[1])?))
  } else {
    None
  };

  let generation: i32 = 0;

  let title = "gol_cpu";
  let fullscreen = true;
  let config = app::Config::new(title, WINDOW_HEIGHT, WINDOW_WIDTH, fullscreen);

  let mut myapp = app::MyApp::new(config, generation, HEIGHT, WIDTH);

  initialize::init_cells(&mut myapp, fp);

  let _ = gui::make_window(myapp);
  /*
  print::print_cells(&mut out, generation, HEIGHT, WIDTH, &cell);
  sleep(Duration::from_secs(1));
  write!(out, "\x1b[{}A", HEIGHT + 3)?;
  out.flush()?;

  loop{
      generation+= 1;
      game::update_cells(HEIGHT, WIDTH, &mut cell);
      print::print_cells(&mut out, generation, HEIGHT, WIDTH, &cell);
      //sleep(Duration::from_secs(1));
      write!(out, "\x1b[{}A", HEIGHT + 3)?;
      out.flush()?;
      if generation%100==0 && generation < 10000 {
          utils::save_cells(generation, HEIGHT, WIDTH, &cell);
      }
  }*/
  Ok(())
}
