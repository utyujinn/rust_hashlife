use mylifegame::hashlife::{Hashlife, Viewport};
use rand::Rng;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Config {
  pub title: String,
  pub window_height: i32,
  pub window_width: i32,
  pub fullscreen: bool,
}

impl Config {
  pub fn new(title: &str, height: i32, width: i32, fullscreen: bool) -> Self {
    Self {
      title: title.to_string(),
      window_height: height,
      window_width: width,
      fullscreen,
    }
  }
}

pub struct MyApp {
  pub config: Config,
  pub generation: i32,
  pub height: usize,
  pub width: usize,
  pub pause: bool,
  pub frame: u32,
  pub period: u32,
  pub period_string: String,
  pub step: usize,
  pub step_string: String,
  pub pixelsize: usize,
  pub pixelsize_string: String,
  pub hl: Hashlife,
  pub viewport: Viewport,
}

impl MyApp {
  pub fn new(config: Config, generation: i32, height: usize, width: usize) -> Self {
    let viewport = Viewport::new(config.window_width as usize, config.window_height as usize);
    Self {
      config,
      generation,
      height,
      width,
      pause: false,
      frame: 0,
      period: 10,
      period_string: "10".to_string(),
      step: 1,
      step_string: "1".to_string(),
      pixelsize: 1,
      pixelsize_string: "1".to_string(),
      hl: Hashlife::new(),
      viewport,
    }
  }
}

pub fn init_cells(myapp: &mut MyApp, fp: Option<BufReader<File>>) {
  let mut pts = Vec::new();
  if fp.is_none() {
    for _ in 0..(((myapp.height * myapp.width) as f32 / 5.0) as i32) {
      let p = (
        rand::rng().random_range(0..myapp.height) as isize,
        rand::rng().random_range(0..myapp.width) as isize,
      );
      pts.push(p);
    }
    myapp.hl = Hashlife::from_points(&pts);
    return;
  }

  let mut px: isize = 0;
  let mut py: isize = 0;

  let reader = fp.unwrap();

  for line in reader.lines().map_while(Result::ok) {
    if let Some(rest) = line.strip_prefix("#P") {
      let nums: Vec<_> = rest.split_whitespace().collect();
      if nums.len() == 2
        && let (Ok(x), Ok(y)) = (nums[0].parse(), nums[1].parse())
      {
        px = x;
        py = y;
      }
      continue;
    }

    if line.starts_with('#') {
      continue;
    }

    let nums: Vec<_> = line.split_whitespace().collect();
    if nums.len() == 2
      && let (Ok(x), Ok(y)) = (nums[0].parse::<isize>(), nums[1].parse::<isize>())
    {
      let xx = x + px;
      let yy = y + py;

      if yy >= 0 && yy < myapp.height as isize && xx >= 0 && xx < myapp.width as isize {
        let p = (yy, xx);
        pts.push(p);
      }
    }
  }
  myapp.hl = Hashlife::from_points(&pts);
}
