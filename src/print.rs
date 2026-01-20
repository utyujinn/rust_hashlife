use std::io::Write;

pub fn print_cells<W: Write>(
  fp: &mut W,
  generation: i32,
  height: usize,
  width: usize,
  cell: &[Vec<i32>],
) {
  writeln!(fp, "generation = {}", generation).unwrap();

  write!(fp, "+").unwrap();
  for _ in 0..width {
    write!(fp, "-").unwrap();
  }
  writeln!(fp, "+").unwrap();

  for row in cell.iter().take(height) {
    write!(fp, "|").unwrap();
    for &val in row.iter().take(width) {
      if val != 0 {
        write!(fp, "\x1b[31m#\x1b[0m").unwrap();
      } else {
        write!(fp, " ").unwrap();
      }
    }
    writeln!(fp, "|").unwrap();
  }

  write!(fp, "+").unwrap();
  for _ in 0..width {
    write!(fp, "-").unwrap();
  }
  writeln!(fp, "+").unwrap();
}
