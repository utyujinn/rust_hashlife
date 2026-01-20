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
  pub step: i32,
  pub zoomrate: i32,
  pub cell: Vec<Vec<i32>>,
}

impl MyApp {
  pub fn new(config: Config, generation: i32, height: usize, width: usize) -> Self {
    Self {
      config,
      generation,
      height,
      width,
      pause: true,
      frame: 0,
      period: 10,
      period_string: "10".to_string(),
      step: 1,
      zoomrate: 100,
      cell: vec![vec![0; width]; height],
    }
  }
}
