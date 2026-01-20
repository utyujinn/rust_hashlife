fn count_adjacent_cells(
  height: usize,
  width: usize,
  cell: &Vec<Vec<i32>>,
  y: isize,
  x: isize,
) -> i32 {
  let mut count = 0;

  for dy in -1..=1 {
    for dx in -1..=1 {
      if dy == 0 && dx == 0 {
        continue;
      }

      let ny = y + dy;
      let nx = x + dx;

      if ny < 0 || ny >= height as isize {
        continue;
      }
      if nx < 0 || nx >= width as isize {
        continue;
      }

      count += cell[ny as usize][nx as usize];
    }
  }
  count
}

pub fn update_cells(height: usize, width: usize, cell: &mut Vec<Vec<i32>>) {
  let mut next = vec![vec![0i32; width]; height];

  for y in 0..height {
    for x in 0..width {
      let n = count_adjacent_cells(height, width, cell, y as isize, x as isize);
      if cell[y][x] != 0 {
        next[y][x] = if n == 2 || n == 3 { 1 } else { 0 };
      } else {
        next[y][x] = if n == 3 { 1 } else { 0 };
      }
    }
  }
  *cell = next;
}
