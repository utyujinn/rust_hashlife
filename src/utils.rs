use std::fs;
use std::fs::File;
use std::io::Write;

pub fn save_cells(generation: i32, height: usize, width: usize, cell: &[Vec<i32>]) {
  let _ = fs::create_dir_all("logs");
  let mut f = File::create(format!("logs/gen{:>04}.lif", generation)).expect("failed to open file");
  writeln!(&mut f, "#Life 1.06").unwrap();

  for (y, row) in cell.iter().enumerate().take(height) {
    for (x, &val) in row.iter().enumerate().take(width) {
      if val != 0 {
        writeln!(&mut f, "{} {}", y, x).unwrap();
      }
    }
  }
}
