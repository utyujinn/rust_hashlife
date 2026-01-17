use std::io::{BufRead,BufReader};
use std::fs::File;
use rand::Rng;

pub fn init_cells(
	height: usize,
	width: usize,
	cell: &mut Vec<Vec<i32>>,
	fp: Option<BufReader<File>>,
) {
	for y in 0..height{
		for x in 0..width{
			cell[y][x] = 0;
		}
	}

	if fp.is_none(){
    for _ in 0..(((height*width) as f32 / 5.0) as u32){
      cell[rand::rng().random_range(0..height)][rand::rng().random_range(0..width)] = 1;
    }
		return;
	}

	let mut px: isize = 0;
	let mut py: isize = 0;

	let reader = fp.unwrap();

	for line in reader.lines().flatten(){
		if let Some(rest)  = line.strip_prefix("#P"){
			let nums: Vec<_> = rest.split_whitespace().collect();
			if nums.len() == 2 {
				if let(Ok(x), Ok(y)) = (nums[0].parse(), nums[1].parse()){
					px=x;
					py=y;
				}
			}
			continue;
		}

		if line.starts_with('#'){
			continue;
		}

		let nums: Vec<_> = line.split_whitespace().collect();
		if nums.len()==2{
			if let(Ok(x), Ok(y)) = (nums[0].parse::<isize>(), nums[1].parse::<isize>()){
				let xx=x+px;
				let yy=y+py;

				if yy>=0&&yy<height as isize &&
					 xx>=0&&xx<width as isize{
						 cell[yy as usize][xx as usize] = 1;
				}
			}
		}
	}
}