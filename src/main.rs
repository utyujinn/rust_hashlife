use std::env;
use std::fs::File;
use std::io::{self,BufReader,Write};
use std::thread::sleep;
use std::time::Duration;

mod game;
mod initialize;
mod print;
mod utils;
mod gui;

const HEIGHT: usize=40;
const WIDTH: usize=70;

fn main()->io::Result<()>{
	let args: Vec<String> = env::args().collect();

	if args.len()>2{
		eprintln!("usage: {} [filename for init]", args[0]);
		return Ok(());
	}

	let fp=if args.len() == 2 {
		Some(BufReader::new(File::open(&args[1])?))
	}else{
		None
	};

	let mut cell = vec![vec![0i32; WIDTH]; HEIGHT];
	let mut generation: i32 = 0;
	let mut out = io::stdout();

	initialize::init_cells(HEIGHT,WIDTH,&mut cell,fp);
	
	gui::make_window();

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
	}
	Ok(())
}
