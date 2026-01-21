# gol_cpu

Cpu implemented in the game of life.

## Todo

- hashlifeの内容は理解できた。バグはあるが、改良してx,y座標を受け取ってそれをGUIとつなげることができた。Edge機能はInfinityのみ利用するため、削除した。しかし、このライブラリには多くの問題が残っている。
- あらゆる関数が不完全で、計算量、メモリ効率が悪い実装となっていた。修正していい感じの動作になるようにしていく必要がある。明日もまだかかりそうだ。
- 時間的にCPUを作成するのは諦めてhashlifeを極めるのも良いかもしれないが、やはりCPUを作りたいので、明日中にhashlifeの実装の修正を終わらせたい。

### 修正案

1. 初期化する際に、再帰の効率が悪い。cacheを用いて効率を良くする。
2. getでLevelを指定して取得できるようにする。ズームアウトした時に、1pxに複数lifeの情報を用いたいことがある。その時に、任意レベルでのPixelのpopulationを取得して、255*population/sizeで色付けすることで、ズームインしてもGUIにいい感じに表示されるようにする。

## Plan

1. eguiによるWindow生成、ピンチイン、ピンチアウト、左右上下移動、任意の位置に好きなブロックを配置
2. RustCrateにあるhashlifeの実装を読み、それを元に広大空間で利用できるhashlifeを独自実装する。
3. 論理ゲートの作成、組み立てスクリプトの作成
4. 加算器の作成
5. メモリの作成
6. プログラムお制御部の作成
7. 出力部分の作成
8. 全体アーキテクチャの構築

### 作業計画

- 1/20 1
- 1/21 2
- 1/22 3,4
- 1/23 5
- 1/24 6
- 1/25 7
- 1/26 8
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
