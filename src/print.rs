use std::io::Write;

pub fn print_cells<W: Write>(
  fp: &mut W,
  generation: i32,
  height: usize,
  width: usize,
  cell: &Vec<Vec<i32>>,
) {
  writeln!(fp, "generation = {}", generation).unwrap();

  write!(fp, "+").unwrap();
  for _ in 0..width {
    write!(fp, "-").unwrap();
  }
  writeln!(fp, "+").unwrap();

  for y in 0..height {
    write!(fp, "|").unwrap();
    for x in 0..width {
      if cell[y][x] != 0 {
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
