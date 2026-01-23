use regex::Regex;
use std::fs;
use std::path::Path;

/// ファイルパスからRLEファイルを読み込んでpoints配列を返す
/// offset_x, offset_y: パターンの左下を配置する座標
pub fn load_rle_as_points<P: AsRef<Path>>(
  path: P,
  offset_x: isize,
  offset_y: isize,
) -> Result<Vec<(isize, isize)>, String> {
  load_rle_as_points_transformed(path, offset_x, offset_y, 0, false)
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
  let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;
  Ok(parse_rle_to_points(
    &content, offset_x, offset_y, rotation, flip,
  ))
}

/// RLE文字列を直接パースしてpoints配列を生成
fn parse_rle_to_points(
  rle_string: &str,
  offset_x: isize,
  offset_y: isize,
  rotation: u8,
  flip: bool,
) -> Vec<(isize, isize)> {
  let re = Regex::new(r"x\s*=\s*(\d+)\s*,\s*y\s*=\s*(\d+)").expect("Regex failed to compile");

  // コメント行と空行を除去
  let mut lines = rle_string
    .lines()
    .map(|line| line.trim())
    .filter(|line| !line.starts_with('#') && !line.is_empty());

  // ヘッダー行からwidth, heightを取得
  let header = lines.next().expect("cannot read rle source");
  let cap = re.captures(header).expect("Rle header is not valid");
  let width: isize = cap.get(1).unwrap().as_str().parse().unwrap();
  let height: isize = cap.get(2).unwrap().as_str().parse().unwrap();

  // RLEデータを1つの文字列に結合
  let rle_data: String = lines.collect();

  let mut points = Vec::new();
  let mut idx: isize = 0; // RLE座標系でのx（左から右）
  let mut idy: isize = 0; // RLE座標系でのy（上から下）
  let mut run_count: isize = 0;

  for ch in rle_data.chars() {
    match ch {
      '0'..='9' => {
        run_count = run_count * 10 + (ch as isize - '0' as isize);
      }
      'b' => {
        // dead cells
        let count = if run_count == 0 { 1 } else { run_count };
        idx += count;
        run_count = 0;
      }
      'o' => {
        // alive cells
        let count = if run_count == 0 { 1 } else { run_count };
        for _ in 0..count {
          // 座標変換して追加
          if let Some(point) =
            transform_point(idx, idy, width, height, offset_x, offset_y, rotation, flip)
          {
            points.push(point);
          }
          idx += 1;
        }
        run_count = 0;
      }
      '$' => {
        // newline
        let count = if run_count == 0 { 1 } else { run_count };
        idy += count;
        idx = 0;
        run_count = 0;
      }
      '!' => {
        // end
        break;
      }
      _ => {
        // 空白や改行は無視
      }
    }
  }

  points
}

/// RLE座標をHashlife座標に変換
/// RLE座標系: 左上が(0,0)、x右向き、y下向き
/// 出力: Hashlife座標系 (y, x) の順
#[allow(clippy::too_many_arguments)]
fn transform_point(
  rle_x: isize,
  rle_y: isize,
  width: isize,
  height: isize,
  offset_x: isize,
  offset_y: isize,
  rotation: u8,
  flip: bool,
) -> Option<(isize, isize)> {
  // RLE座標系をパターン座標系に変換
  // RLE: 左上が(0,0)、y軸下向き
  // パターン座標: 左下が(0,0)、y軸上向き
  let mut px = rle_x;
  let py = height - 1 - rle_y;

  // 1. フリップ（回転前に適用）- 左右反転
  if flip {
    px = width - 1 - px;
  }

  // 2. 回転（時計回り、左下原点基準）
  let (rx, ry) = match rotation % 4 {
    0 => (px, py),                          // 0°: そのまま
    1 => (py, width - 1 - px),              // 90°時計回り
    2 => (width - 1 - px, height - 1 - py), // 180°
    3 => (height - 1 - py, px),             // 270°時計回り
    _ => unreachable!(),
  };

  // オフセットを適用
  let final_x = offset_x + rx;
  let final_y = offset_y + ry;

  // Hashlifeの座標系に合わせて (y, x) の順序で返す
  Some((final_y, final_x))
}
