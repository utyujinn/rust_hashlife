use hashlife::Edge;
use hashlife::Hashlife;

fn main() {
  let buf: Vec<u8> = [0, 0, 1, 0, 1, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0].to_vec();
  let mut hl = Hashlife::from_array(buf, 4, 4, Edge::Infinite);
  for y in -2..2 {
    for x in -2..2 {
      print!("{:?}", hl.get(x, y));
    }
    println!();
  }
  for _ in 0..10 {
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
