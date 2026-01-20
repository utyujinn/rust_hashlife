# gol_cpu

Cpu implemented in the game of life.

## Todo

- 簡易的だが、描画ができた。
- 画面に表示したいものを以下にまとめる。
- ボタン関連：シミュレーションの再生、停止、画面のズームイン、ズームアウト、シミュレーション速度の変更、ステップ数変更
- UI関連：グリッド、世代表示、カーソル位置の座標表示、
- 機能：マップ上でクリックした時にそこに生を発生させる。
- やっていこう。

順番

- Bottompanelにて

1. 世代表示
2. 再生、停止ボタンpause
3. シミュレーション周期の指定period
4. １シミュレーションあたりのステップ数の指定step
5. ズームイン、ズームアウトボタンの作成zommrate
6. マウス座標の表示
7. クリックしたらそこに生物を生成

## Plan

1. eguiによるWindow生成、ピンチイン、ピンチアウト、左右上下移動、任意の位置に好きなブロックを配置
2. 疎行列を表すCompressedSparseRow形式を実装
3. 論理ゲートの作成、組み立てスクリプトの作成
4. 加算器の作成
5. メモリの作成
6. プログラムお制御部の作成
7. 出力部分の作成
8. 全体アーキテクチャの構築

### 作業計画

1/20 1,2
1/21 3,4
1/22 5
1/23 6
1/24 7
1/25 8
残りは調整期間

## オンボーディング

### Before attending

```cmd
lefthook install
```

### Debian

```cmd
sudo apt-get install libxkbcommon-x11-0 xkb-data mesa-utils libegl1
sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
cargo run
```

### nixos

```cmd
nix-shell
cargo run
```
