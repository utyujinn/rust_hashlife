use rand::Rng;
use std::fs::File;
use std::io::{BufRead, BufReader};

use crate::app;

pub fn init_cells(myapp: &mut app::MyApp, fp: Option<BufReader<File>>) {
  for y in 0..myapp.height {
    for x in 0..myapp.width {
      myapp.cell[y][x] = 0;
    }
  }

  if fp.is_none() {
    for _ in 0..(((myapp.height * myapp.width) as f32 / 5.0) as i32) {
      myapp.cell[rand::rng().random_range(0..myapp.height)]
        [rand::rng().random_range(0..myapp.width)] = 1;
    }
    return;
  }

  let mut px: isize = 0;
  let mut py: isize = 0;

  let reader = fp.unwrap();

  for line in reader.lines().flatten() {
    if let Some(rest) = line.strip_prefix("#P") {
      let nums: Vec<_> = rest.split_whitespace().collect();
      if nums.len() == 2 {
        if let (Ok(x), Ok(y)) = (nums[0].parse(), nums[1].parse()) {
          px = x;
          py = y;
        }
      }
      continue;
    }

    if line.starts_with('#') {
      continue;
    }

    let nums: Vec<_> = line.split_whitespace().collect();
    if nums.len() == 2 {
      if let (Ok(x), Ok(y)) = (nums[0].parse::<isize>(), nums[1].parse::<isize>()) {
        let xx = x + px;
        let yy = y + py;

        if yy >= 0 && yy < myapp.height as isize && xx >= 0 && xx < myapp.width as isize {
          myapp.cell[yy as usize][xx as usize] = 1;
        }
      }
    }
  }
}
