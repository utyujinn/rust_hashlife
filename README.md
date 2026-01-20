# gol_cpu

Cpu implemented in the game of life.

## Todo

- CSR形式によって、粗行列でセルの更新ができるようにしよう。
- 行ごとに巡回すると考える。セルを更新する時には、今の自分の行とその上下の行の情報が必要である。
- １行毎に、進みながら隣の行と一緒に進んで更新していくことで、nを生物の数とするとO(n)で実装できるだろう。

- それが終わったら、もう一つやることがある。画面の移動だ。これが終了した後、フィールドが広大になる。上下左右キーでビューの場所を移動できるようにするといいだろう。
- issue2でやることは以上だ。やっていこう。

- CSRで、値を挿入する際に、Colは配列の間に挿入する必要があり、Compressed_rowは挿入し、その後の値を区間加算する必要がある。挿入からの区間加算はBITでlognで実装できる？挿入もアルゴリズム的にlog(n)でできるかな。否、値の挿入はできない。

- 調べると、hashlifeという方法でGollyが実装されていることがわかった。Rustのライブラリを調べると、v0.0.0のhashlifeというライブラリが見つかった。不具合が出る気がするが、コードを持ってきて改良したら使えそうだ。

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
