use itertools::Itertools;
use regex::Regex;
use std::fs;
use std::path::Path;

use crate::hashlife::Automata;

pub struct RleData {
  pub width: u32,
  pub height: u32,
  pub cells: Vec<Automata>,
}

impl RleData {
  /// RleDataをpoints配列に変換（変換なし）
  pub fn to_points(&self, offset_x: isize, offset_y: isize) -> Vec<(isize, isize)> {
    self.to_points_transformed(offset_x, offset_y, 0, false)
  }

  /// RleDataをpoints配列に変換（回転・フリップ対応）
  /// offset_x, offset_y: パターンの左下を配置する座標
  /// rotation: 0=0°, 1=90°, 2=180°, 3=270°（時計回り）
  /// flip: true=左右反転（回転前に適用）
  pub fn to_points_transformed(
    &self,
    offset_x: isize,
    offset_y: isize,
    rotation: u8,
    flip: bool,
  ) -> Vec<(isize, isize)> {
    let mut points = Vec::new();
    let w = self.width as isize;
    let h = self.height as isize;

    for (i, cell) in self.cells.iter().enumerate() {
      if *cell == Automata::Alive {
        let rle_x = (i as u32 % self.width) as isize;
        let rle_y = (i as u32 / self.width) as isize;

        // RLE座標系をパターン中心基準の座標に変換
        // RLE: 左上が(0,0)、y軸下向き
        // パターン座標: 左下が(0,0)、y軸上向き
        let mut px = rle_x;
        let py = h - 1 - rle_y;

        // 1. フリップ（回転前に適用）- 左右反転
        if flip {
          px = w - 1 - px;
        }

        // 2. 回転（時計回り、左下原点基準）
        let (rx, ry) = match rotation % 4 {
          0 => (px, py),                  // 0°: そのまま
          1 => (py, w - 1 - px),          // 90°時計回り
          2 => (w - 1 - px, h - 1 - py),  // 180°
          3 => (h - 1 - py, px),          // 270°時計回り
          _ => unreachable!(),
        };

        // 回転後のサイズを考慮してオフセットを適用
        let final_x = offset_x + rx;
        let final_y = offset_y + ry;

        // Hashlifeの座標系に合わせて (y, x) の順序で格納
        points.push((final_y, final_x));
      }
    }

    points
  }
}

#[derive(Eq, PartialEq, Debug)]
enum RleCharacter {
  Number,
  NewLine,
  Dead,
  Alive,
  End,
}

#[derive(Debug, Copy, Clone)]
enum RleToken {
  Number(u32),
  NewLine,
  Dead,
  Alive,
  End,
}

#[derive(Debug, Copy, Clone)]
enum RleElement {
  NewLine(u32),
  Dead(u32),
  Alive(u32),
  End,
}

/// ファイルパスからRLEファイルを読み込んでRleDataを返す
pub fn load_rle_file<P: AsRef<Path>>(path: P) -> Result<RleData, String> {
  let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;
  Ok(load_single_rle(&content))
}

/// ファイルパスからRLEファイルを読み込んでpoints配列を返す
/// offset_x, offset_y: パターンの左下を配置する座標
pub fn load_rle_as_points<P: AsRef<Path>>(
  path: P,
  offset_x: isize,
  offset_y: isize,
) -> Result<Vec<(isize, isize)>, String> {
  let rle_data = load_rle_file(path)?;
  Ok(rle_data.to_points(offset_x, offset_y))
}

/// ファイルパスからRLEファイルを読み込んでpoints配列を返す（回転・フリップ対応）
/// offset_x, offset_y: パターンの左下を配置する座標
/// rotation: 0=0°, 1=90°, 2=180°, 3=270°（時計回り）
/// flip: true=左右反転（回転前に適用）
pub fn load_rle_as_points_transformed<P: AsRef<Path>>(
  path: P,
  offset_x: isize,
  offset_y: isize,
  rotation: u8,
  flip: bool,
) -> Result<Vec<(isize, isize)>, String> {
  let rle_data = load_rle_file(path)?;
  Ok(rle_data.to_points_transformed(offset_x, offset_y, rotation, flip))
}

/// RLE文字列からRleDataをパース
pub fn load_single_rle(rle_string: &str) -> RleData {
  let re = Regex::new(r"x\s*=\s*(\d+)\s*,\s*y\s*=\s*(\d+)").expect("Regex failed to compile");

  // The iterator starts here
  let mut iterator_to_xy_line = rle_string
    .lines()
    .map(|line| line.trim_start())
    // remove comment lines
    .filter(|line| !line.starts_with("#"))
    // remove empty lines
    .filter(|line| !line.trim().is_empty());

  let xy_line = iterator_to_xy_line.next().expect("cannot read rle source");

  // collect the width and height
  let cap = re.captures(xy_line).expect("Rle string input is not valid");
  let x = String::from(cap.get(1).unwrap().as_str());
  let y = String::from(cap.get(2).unwrap().as_str());
  let width_from_file: u32 = x
    .parse()
    .unwrap_or_else(|_| panic!("error parsing x (`{}`)", x));
  let height_from_file: u32 = y
    .parse()
    .unwrap_or_else(|_| panic!("error parsing y (`{}`)", y));

  let mut cells = iterator_to_xy_line
    // Convert to chars
    .flat_map(|line| line.chars())
    // Identify adjacent tokens and group them together
    .chunk_by(|c| match *c {
      'b' => RleCharacter::Dead,
      'o' => RleCharacter::Alive,
      '$' => RleCharacter::NewLine,
      '!' => RleCharacter::End,
      _ => RleCharacter::Number,
    })
    .into_iter()
    // Convert characters into tokens (particularly Number)
    .map(|(key, group)| match key {
      RleCharacter::Dead => RleToken::Dead,
      RleCharacter::Alive => RleToken::Alive,
      RleCharacter::NewLine => RleToken::NewLine,
      RleCharacter::End => RleToken::End,
      RleCharacter::Number => RleToken::Number(group.collect::<String>().parse::<u32>().unwrap()),
    })
    // A super simple parser
    .batching(|it| match it.next() {
      None => None,
      Some(RleToken::Dead) => Some(RleElement::Dead(1)),
      Some(RleToken::Alive) => Some(RleElement::Alive(1)),
      Some(RleToken::NewLine) => Some(RleElement::NewLine(1)),
      Some(RleToken::End) => Some(RleElement::End),
      Some(RleToken::Number(x)) => match it.next() {
        None => None,
        Some(RleToken::Dead) => Some(RleElement::Dead(x)),
        Some(RleToken::Alive) => Some(RleElement::Alive(x)),
        Some(RleToken::NewLine) => Some(RleElement::NewLine(x)),
        Some(RleToken::Number(_)) => panic!("have a number after a number."),
        Some(RleToken::End) => panic!("cannot have multiple ends"),
      },
    })
    // Split up by lines
    .collect::<Vec<RleElement>>()
    .into_iter()
    .chunk_by(|key| !matches!(key, RleElement::NewLine(_) | RleElement::End))
    .into_iter()
    // Oranise into (line, newline_or_end)
    .map(|(_, group)| group.collect::<Vec<RleElement>>())
    .chunks(2)
    .into_iter()
    .map(|mut it| {
      let line = it.next().expect("No next iterator");
      let new_line_or_end = *it
        .next()
        .expect("No next iterator")
        .first()
        .expect("Missing newline element");
      (line, new_line_or_end)
    })
    // Convert from RleElements to Vec<Automata>
    .flat_map(|(line, newline_or_end): (Vec<RleElement>, RleElement)| {
      let complete_line = construct_line(line, width_from_file);
      let newlines = if let RleElement::NewLine(x) = newline_or_end {
        vec![Automata::Dead; ((x - 1) * width_from_file) as usize]
      } else {
        vec![]
      };
      let mut section = Vec::new();
      section.extend(complete_line);
      section.extend(newlines);
      section
    })
    // Expand
    .collect::<Vec<Automata>>();

  cells.extend(vec![
    Automata::Dead;
    (width_from_file * height_from_file) as usize
      - cells.len()
  ]);

  RleData {
    width: width_from_file,
    height: height_from_file,
    cells,
  }
}

/// RleElementのリストから1行分のAutomata配列を構築
fn construct_line(elements: Vec<RleElement>, width: u32) -> Vec<Automata> {
  let mut line = Vec::with_capacity(width as usize);

  for element in elements {
    match element {
      RleElement::Alive(count) => {
        line.extend(vec![Automata::Alive; count as usize]);
      }
      RleElement::Dead(count) => {
        line.extend(vec![Automata::Dead; count as usize]);
      }
      _ => {}
    }
  }

  // 行の残りをDeadで埋める
  if line.len() < width as usize {
    line.extend(vec![Automata::Dead; width as usize - line.len()]);
  }

  line
}
