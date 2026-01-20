use std::fs;
use std::fs::File;
use std::io::Write;

pub fn save_cells(generation: i32, height: usize, width: usize, cell: &Vec<Vec<i32>>) {
  fs::create_dir_all("logs");
  let mut f = File::create(format!("logs/gen{:>04}.lif", generation)).expect("failed to open file");
  writeln!(&mut f, "#Life 1.06").unwrap();

  for y in 0..height {
    for x in 0..width {
      if cell[y][x] != 0 {
        writeln!(&mut f, "{} {}", y, x).unwrap();
      }
    }
  }
}
