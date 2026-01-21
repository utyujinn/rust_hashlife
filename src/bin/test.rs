use mylifegame::hashlife::Hashlife;

fn main() {
  let points: [(isize, isize); 6] = [
    (0, 0),
    (1, 0),
    (1, 1),
    (1, 2),
    (-1, 1),
    (100000000, 100000000),
  ];
  let mut hl = Hashlife::from_points(&points);
  for y in -2..2 {
    for x in -2..2 {
      print!("{:?}", hl.get(x, y));
    }
    println!();
  }
  for _ in 0..8 {
    hl.next_generation();
  }
  println!();
  for y in -4..4 {
    for x in -4..4 {
      print!("{:?}", hl.get(x, y));
    }
    println!();
  }
}
