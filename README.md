# lifegame

## 環境構築

```cmd
lefthook install
```

### コンパイル

- Debian

```cmd
sudo apt-get install libxkbcommon-x11-0 xkb-data mesa-utils libegl1
sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
cargo run
```

- nixos

```cmd
nix-shell
cargo run
```

- 引数

`--save`をつけると、毎世代、セルの状態を保存する。
`.life`形式のファイル(後述)を指定すると、そのファイルに記載されたように複数のrleファイルを配置することができる。

- 例

```cmd
cargo run -- life/or.life --save
cargo run -- life/and.life
```

## 追加した機能

- eguiによる画面出力
- hashlifeライブラリの作成
- rleファイルのロード、セーブ機能
- 基本素子AND、ORの実装

## 各機能詳細

### eguiによる画面出力

`gui.rs`にて、GUIでのフロントエンド実装をした。`CentralPanel`にて、ウィンドウ中央部にライフゲームの盤面を出力し、`TopBottomPanel`を用いて、画面下側のバーから表示レイアウトを操作できるようにした。stepを変化することで、高速に数万、数十万、数百万世代スキップしてシミュレーションを行うことができる。
<img width="1919" height="1079" alt="image" src="https://github.com/user-attachments/assets/bca2110d-654d-48e1-8645-8c2c550e69f9" />
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/dc27e514-5e68-44c9-9853-877a23d12cd2" />
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/caf372c1-8c0e-417a-8f7a-d378eab4e106" />

ズームアウトした際は、そのセルの生存セルの密度に応じてグレースケールで色が変化するようにした。hashlifeアルゴリズムにより、軽量に動作する。
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/b408180f-79f8-4136-b2f3-c2cfd484cad4" />

### hashlifeライブラリの作成

`hashlife.rs`にて、ライフゲームのシミュレーションを高速に実行できる、hashlifeライブラリを作成した。これを用いると、元々はすべてのセルに対して演算をしないといけなかったために、範囲の一辺の長さを $n  $とすると計算量が $O(n^2) $かかってしまっていたところが、時間的、空間的に計算をスキップしながら計算可能となり、高速なシミュレーションが可能となる。RustのCrateにhashlifev0.0.0というものがあり、そちらを当初利用しようとしたものの、縦横nxnのものに対して処理をしようとした時に、hashlifeの利点である時間的、空間的ステップが出来ず、空間的には $O(n^2) $の計算量、時間的にも $n $ステップ進める時に $O(logn) $でできるはずが $O(n) $の計算量が必要となっている実装であった。そのため、独自改良を施し、より高速な演算が可能となるようにした。

Hashlife構造体は、cache,top,generationの3つの要素を持つ。topには、作成する木の頂点が格納され、generationには今の世代、キャッシュには過去に利用したセルの進化の履歴が蓄積されていく。ここから、hashlifeアルゴリズムの解説をしていく。

<img width="1058" height="501" alt="image" src="https://github.com/user-attachments/assets/6138558e-113c-4721-a153-8610f70e05a7" />

Hashlifeアルゴリズムは、1984年にBill Gosperによって作成された、lifegameを実行するためのアルゴリズムだ。主に、四分木とキャッシュの２つによってアルゴリズムは表される。

四分木のそれぞれの頂点、ノードは自分の深さの情報であるlevelと、その範囲に存在している生きているセルの数を表すpopulation, 自分自身よりひとつ深いノード群を表すchildren、そして子供の状態から計算されるhashの4つから構成されている。このノードは、深さに応じて大きさが変化する。具体的には、levelが0のノードは縦横それぞれ $2^0 $の長さで、levelが $n $のノードは、縦横がそれぞれ $2^n $の長さの範囲を表している。すなわち、levelが $n $であるノードの面積は $2^n \times 2^n = 2^{2n} $となり、そこのノード範囲の最大生存セル数は $2^{2n} $となる。

<img width="1186" height="461" alt="image" src="https://github.com/user-attachments/assets/9ec3c1a2-56bb-4fc7-887e-8f64abe78180" />


そして、childrenには、levelが一つ低いノードが4つ格納される。level0のノードは子供を持たない。レベルが1以上のノードは、縦と横の長さがそれぞれ $2^n $なので、levelが $n-1 $の、縦横の長さが $2^{n-1} $になった子供を4つずつもつ。これが四分木である所以だ。

<img width="1186" height="441" alt="image" src="https://github.com/user-attachments/assets/184bcaa6-244a-489b-a050-1010880ca673" />

ここで、lifegameは、隣り合うセルの情報のみしか用いることが出来ないため、情報が伝わる速度は最大でも、一世代に1セル分ずつということが分かる。この事実を用いて、ある正方形領域、ノードについて考察してみる。ここにLevelが $n $であるノードがあるとする。すると、このノードの外側にある領域の情報が今注目しているノードの内側へとどのような速度で侵食していくだろうか。注目しているノードを縦横4分割、合計16分割し、その中心部分の4つのエリアを新しいノードとして持ってくるとする。すると、そのエリアに、元ノードの外側の情報がたどり着くのは、 $2^n/4 $世代先になる。これが何を表しているかというと、**levelがnのノードがあったとき、その内側のlevelが $n-1 $のノードの $2^n/4 $世代後までの状態は、既にそのノードのみで決定されている**ということだ。

<img width="1333" height="603" alt="image" src="https://github.com/user-attachments/assets/252659df-bba1-45cd-83e8-c5196afd9c36" />

以上の考えより、あるlevelが $n $のノードの内側のレベル $n-1 $のノードの $2^n/4 $世代先のノードの状態は既にそのノードの状態から確定しているということは納得していただけたと思う。ここから、その状態を如何にして高速に計算するかを説明する。ここがhashlifeアルゴリズムの肝となる部分だ。

ここで、ノナント(nonants)というものが登場する。これは、Levelが2以上のノードについて一対一で対応させることができるノード群のようなものだ。ノナントは、9つのノードの集合体である。実際には、Levelが3以上のノードについて、これを用いて考える。具体例として、8x8のレベル3のノードについて考えていく。ノナントは以下の画像のようにノードを16分割し、それを2x2の正方形領域9個を取り出すことで、レベル2のノード９個を得ることができる。

<img width="1215" height="549" alt="image" src="https://github.com/user-attachments/assets/4f978afc-b3de-4725-9a09-4e1b06d1d318" />

今、これらのノナントを構成するノード群はそれぞれ隣り合うノードと、 $2^n/4 $ずつ重なって構成されている。これより、これら各ノードに対して前述した、**levelがnのノードがあったとき、その内側のlevelがn-1のノードの $2^n/4 $世代後までの状態は、既にそのノードのみで決定されている**を適用すると、ノナントを構成するそれぞれのレベル2のノードに対して、Level1のノードの1世代後の状態が既に決定されていることとなる。

<img width="423" height="402" alt="image" src="https://github.com/user-attachments/assets/0eb35fe4-d37d-4fe8-9999-9fac72c3bb97" />

以上より、この6x6の領域に関して、1世代後の領域を得ることができたこととなる。続いて、この6x6の領域を更に9分割し、4x4のノードを4つ用意する。そして、同様に**levelがnのノードがあったとき、その内側のlevelがn-1のノードの $2^n/4 $世代後までの状態は、既にそのノードのみで決定されている**を適用すると、新たに作成したレベル2のノードに対して、level1の内側ノードの更に1世代後の状態が既に決定されているということとなる。

<img width="1213" height="435" alt="image" src="https://github.com/user-attachments/assets/a84589b2-ace7-4fad-983d-d208c97a14cf" />

以上の議論を一般化すると、Level nのノードがあった時に、Level n-1のノナントによるノード群に変換、 $n-2 $の $(\frac{3}{4}n \times \frac{3}{4}n) $の大きさの $2^{n-3} $世代後の状態を取得。更にそこから4つのLevel n-1のノードに変換し、それぞれに対して世代を進めることで、更に $2^{n-3} $世代進めることができる。それらを合成し、結果として、levelが $n-1 $の世代が $2^{n-2} $進んだノードを得ることができる。ということである。

<img width="1439" height="936" alt="image" src="https://github.com/user-attachments/assets/393cfc39-1f0b-4cf1-84e0-a72940dc7539" />

さて、以上で仕組みは説明できた。それではどのようにしてそれを高速に実行するかということを考えていく。以上のものを純粋に実装すると、計算量がnに応じて指数関数的に上昇してしまう。それではどうするかと言うと、キャッシュを用いるのである。今回の私の実装では、キャッシュを3つ用意した。joinキャッシュと、そのノードから可能な最大数のステップをした時に利用できるstepキャッシュ、そして、指定した回数の世代分だけ進むときに利用できるstep_partialキャッシュである。それぞれのキャッシュについて、一つずつ説明していく。

joinキャッシュは、４つのノードから計算されるハッシュ値をキーとしてノードへの参照を返すハッシュマップとなっている。これを利用するのは、新しいレイアウトのノードが現れた時である。キャッシュには、ノードがそれぞれ独立して格納されている。キャッシュ内の全てのノードは、それらの子孫全ての情報を保持している。このキャッシュを用いることで、同じ状態のノードが複数生成されないようになっている。すなわち、四分木は、木に見えて、同じ子供を共通して保持した木なのである。

<img width="1492" height="483" alt="image" src="https://github.com/user-attachments/assets/aafc704b-247f-47a4-a306-417514fb7200" />

stepキャッシュは、ノードLevel nをキーとして、それを $2^{n-2} $世代進んだノードLevel n-1への参照を返すハッシュマップとなっている。これによって、一度計算したノードに対するステップは、キャッシュから取り出すだけで計算が終了することとなる。

<img width="1528" height="601" alt="image" src="https://github.com/user-attachments/assets/ec5136bd-4cfa-4e61-8ae7-a84051e2e6e4" />

step_partialキャッシュは、stepキャッシュと同様に、ノードを受け取ってノードを返すが、キーとして、kを追加して、 $2^{k-2} $世代進めたノードへの参照を返却する。このキャッシュによって、大きなLifegameのフィールドに対しても刻んだ世代先の情報を得ることができるようになる。

以上がHashlifeの動作の概要である。詳細なプログラムは、コード`hashlife.rs`を参照されたい。

### RLEファイルのロード、セーブ機能

lifegameのパターンを表す際によく使われている形式として、rleがある。これをロード、セーブできる機能を`rle_loader.rs`にて作成した。汎用性を高めるために、読み込む際に、左右反転、90度回転ができるように記述した。

RLE形式について説明する。ライフゲームのセルの集合はRLE形式によって記述されることがある。これは、ランレングスエンコードを用いたもので、以下のような形式で表される。

```rle
#C This is a glider.
x = 3, y = 3
bo$2bo$3o!
```

以上のコードは、グライダーを表したものである。
`#C`はコメント行、x,yで縦幅横幅を表し、bが死んでいるセル、oが生きているセルを表す。$は改行を表し、!が終了を示し、!以降の文字は無視される。以上のrleファイルを読み込むと、次のようなセルが現れる。oは生きているセル、xは死んでいるセルを表したものである。

<img width="56" height="54" alt="image" src="https://github.com/user-attachments/assets/3bafbd04-7c9d-4c05-9d58-17cb8119c53a" />

追加で、rleファイルの配置が容易となるよう、lifeフォーマットというものを作成した。

`#`はコメント行、それ以外の内容は、以下のフォーマットで表される。

```life
素子の名前 x座標 y座標 [回転(90度ずつ右に回転) 任意] [左右反転 任意]
```

以下は、OR素子をグライダーとイーターを用いて作成するのに用いたlifeファイルである。

```life
gg_1 150 120 1 0
cell 0 0
gg 0 60
glider_1 135 88 1 0
glider_1 120 73 1 0
glider_1 105 58 1 0
eater 121 56 2 0
```

### 基本素子AND、ORの実装

hashlifeライブラリを用いて広大な空間を用意できたため、任意の回路を作成し、現実的な時間で実行できるようになった。基本素子である、AND,ORゲートをグライダーを用いて作成した。

- AND

<img width="1672" height="614" alt="image" src="https://github.com/user-attachments/assets/3824aa05-465d-45e1-8428-c8ddf34e1b25" />

- OR

<img width="706" height="407" alt="image" src="https://github.com/user-attachments/assets/aeababad-2fb7-4d99-8576-e7fccc159608" />
<img width="709" height="409" alt="image" src="https://github.com/user-attachments/assets/9b5fcdf7-8f59-437d-af94-37f19b4223e3" />

## まとめ

今回の課題で、時間的、空間的に高速なシミュレーションを実現できた。今後はこれを用いてより複雑な論理演算回路を実現することを目指す。

## 参考文献
- [LifeWiki](https://conwaylife.com/wiki/Main_Page)
- [Hashlife](https://github.com/mafm/HashLife)
- [Crate hashlife](https://docs.rs/hashlife/latest/hashlife/)
- [Digital Logic Gates on Conway's Game of Life](https://nicholas.carlini.com/writing/2020/digital-logic-game-of-life.html)
- [Building a computer in Conway's game of life](https://www.nicolasloizeau.com/gol-computer)
