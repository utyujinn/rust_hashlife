# gol_cpu

Cpu implemented in the game of life.

## Todo

- ようやくhashlifeが完成し、大きなマップに実装する準備が整った。ここから情報を扱えるような仕組みを組んでいく。論理ゲートの作成、組み立て、加算器の作成を今日中にやっていきたい。
- RLEという形式でネットにいくつかのコンポーネントがアップロードされている。CrateにRLEloaderがあるが、単体のRLEを読み込んで、その領域分のVectorを返す、今の実装に合わせるには冗長な実装となっている。これを修正して、効率的なRLE_loaderを実装する。
- 現在、LWSSによる信号伝達を試みていたが、ゲートが複雑に鳴ってしまったり、２つの素子glider,lwssを考えないといけなかったりと苦しくなってきた。gliderのみを用いた実装に戻すのが良い気がしてきた。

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
