use mylifegame::hashlife::Automata;
use mylifegame::hashlife::Hashlife;
use std::fs;
use std::fs::File;
use std::io::Write;

pub fn save_cells(generation: i32, height: usize, width: usize, hl: &Hashlife) {
  let _ = fs::create_dir_all("logs");
  let mut f = File::create(format!("logs/gen{:>04}.lif", generation)).expect("failed to open file");
  writeln!(&mut f, "#Life 1.06").unwrap();

  for y in 0..height {
    for x in 0..width {
      if hl.get(y as isize - 30, x as isize - 30) == Some(Automata::Alive) {
        writeln!(&mut f, "{} {}", y, x).unwrap();
      }
    }
  }
}
