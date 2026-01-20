pub struct Config {
  pub title: String,
  pub window_height: u32,
  pub window_width: u32,
  pub fullscreen: bool,
}

impl Config {
	pub fn new(title: &str, height:u32,width:u32,fullscreen:bool) -> Self{
		Self {title:title.to_string(), window_height:height,window_width:width,fullscreen:fullscreen}
	}
}

pub struct MyApp{
  pub config: Config,
  pub generation: u32,
  pub height: usize,
  pub width: usize,
  pub cell: Vec<Vec<u32>>,
}

impl MyApp {
	pub fn new(config:Config, generation:u32, height:usize,width:usize) -> Self{
    Self {config:config,generation:generation,height:height,width:width,cell:vec![vec![0;width];height]}
	}
}

