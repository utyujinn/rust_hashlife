//pub mod rle_loader;
use hashlife::Automata;

use std::cmp::max;
use std::cmp::min;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

//Node->木の頂点。状態は、ノードとその子どもの４つの状態木によって表現される。
//ノードには深さがある。level。0は葉で、それ以降は分岐となる。
//各ノードには密度がある。どれくらいのAutomataが生きているかを表している。ノードが葉の時、１か０をとる。
//ハッシュライフのアルゴリズムにあるノードは四分木として表される。Level０はNoneとなる。

#[derive(Debug)]
pub struct Node {
  level: usize,
  population: usize,
  hash: u64,
  children: Option<Children>,
}

impl PartialEq for Node {
  fn eq(&self, other: &Node) -> bool {
    self.level == other.level && self.population == other.population && self.hash == other.hash
  }
}

impl Eq for Node {}

#[derive(Hash, Debug)]
struct Children {
  nw: Rc<Node>,
  ne: Rc<Node>,
  sw: Rc<Node>,
  se: Rc<Node>,
}

pub enum Edge {
  Torus,
  Truncate,
  Infinite,
}

struct GrandChildren {
  nwnw: Rc<Node>,
  nwne: Rc<Node>,
  nwsw: Rc<Node>,
  nwse: Rc<Node>,
  nenw: Rc<Node>,
  nene: Rc<Node>,
  nesw: Rc<Node>,
  nese: Rc<Node>,
  swnw: Rc<Node>,
  swne: Rc<Node>,
  swsw: Rc<Node>,
  swse: Rc<Node>,
  senw: Rc<Node>,
  sene: Rc<Node>,
  sesw: Rc<Node>,
  sese: Rc<Node>,
}

struct GrandAutomata {
  nwnw: Automata,
  nwne: Automata,
  nwsw: Automata,
  nwse: Automata,
  nenw: Automata,
  nene: Automata,
  nesw: Automata,
  nese: Automata,
  swnw: Automata,
  swne: Automata,
  swsw: Automata,
  swse: Automata,
  senw: Automata,
  sene: Automata,
  sesw: Automata,
  sese: Automata,
}

struct Nonants {
  nw: Rc<Node>,
  ne: Rc<Node>,
  sw: Rc<Node>,
  se: Rc<Node>,
  n_: Rc<Node>,
  s_: Rc<Node>,
  w_: Rc<Node>,
  e_: Rc<Node>,
  c_: Rc<Node>,
}

pub struct Hashlife {
  cache: Cache,
  edge: Edge,
  top: Option<Rc<Node>>,
  previous: Option<Rc<Node>>,
  generation: usize,
}

struct Cache {
  join: HashMap<u64, Rc<Node>>,
  step: HashMap<Rc<Node>, Rc<Node>>,
  dead: Option<Rc<Node>>,
  alive: Option<Rc<Node>>,
}

impl Cache {
  fn new() -> Self {
    Self {
      join: HashMap::new(),
      step: HashMap::new(),
      dead: None,
      alive: None,
    }
  }
}

struct ConstructionParameters<'a> {
  level: usize,
  vector: &'a Vec<u8>,
  width: usize,
  height: usize,
  bound: BoundingBox,
}

#[derive(Debug)]
pub struct BoundingBox {
  top: isize,
  bottom: isize,
  left: isize,
  right: isize,
}

impl BoundingBox {
  fn new(x: isize, y: isize, level: usize) -> Self {
    let level_delta = level;
    let pow2ld = 2isize.pow(level_delta as u32);
    let top = y * pow2ld + pow2ld - 1;
    let bottom = y * pow2ld;
    let left = x * pow2ld;
    let right = x * pow2ld + pow2ld - 1;

    assert!(top >= bottom, "top: {}, bottom: {}", top, bottom);
    assert!(left <= right, "left: {}, right: {}", left, right);

    Self {
      top,
      bottom,
      left,
      right,
    }
  }

  pub fn from(top: isize, bottom: isize, left: isize, right: isize) -> Self {
    Self {
      top,
      bottom,
      left,
      right,
    }
  }

  fn collides(&self, other: &BoundingBox) -> bool {
    let other_below_self = other.top < self.bottom;
    let other_above_self = other.bottom > self.top;
    let other_right_of_self = other.left > self.right;
    let other_left_of_self = other.right < self.left;
    return !(other_below_self || other_above_self || other_right_of_self || other_left_of_self);
  }

  fn width(&self) -> usize {
    (self.right - self.left + 1) as usize
  }

  fn height(&self) -> usize {
    (self.top - self.bottom + 1) as usize
  }

  fn index(&self, x: isize, y: isize) -> usize {
    let width = (self.right - self.left) as usize + 1;
    let idx_height = (self.top - self.bottom) as usize;
    let x_adjusted = (x - self.left) as usize;
    let y_adjusted = (y - self.bottom) as usize;
    width * (idx_height - y_adjusted) + x_adjusted
  }
}

impl Hashlife {
  fn new() -> Self {
    Self {
      cache: Cache::new(),
      edge: Edge::Infinite,
      top: None,
      previous: None,
      generation: 0,
    }
  }

  //４つのノードを受け取って、その下の一つ深い階層のノード参照を返す。ex.4x4のノード4つを受け取って、8x8のノードを返す。
  fn join(&mut self, nw: Rc<Node>, ne: Rc<Node>, sw: Rc<Node>, se: Rc<Node>) -> Rc<Node> {
    let children = Children::from(&nw, &ne, &sw, &se);
    let level = nw.level + 1;
    assert_eq!(nw.level, ne.level);
    assert_eq!(nw.level, sw.level);
    assert_eq!(nw.level, se.level);
    let population = nw.population + ne.population + sw.population + se.population;
    let hash = calculate_hash(&children);
    if let Some(ref_to_node) = self.cache.join.get(&hash) {
      return Rc::clone(ref_to_node);
    }
    let children = Some(children);
    let node = Node {
      level,
      population,
      hash,
      children,
    };

    let node = Rc::new(node);
    self.cache.join.insert(hash, Rc::clone(&node));
    return node;
  }

  //ノードを受け取って、そのノナントを返す。ノナントとは、次の世代を計算するための9個あるノード軍。一つのノードからは、そのノードの1/4の範囲しか次のノードを計算できない。9個のノードを組み合わせることで、9/16の範囲の次世代、2^hoge世代先の状態を計算できるようになる。ex.8x8のノードを受け取って、その左上4x4,上4x4,右上4x4、。。。と9このノードを組み合わせたノナントを返す。
  fn into_nonants(&mut self, node: Rc<Node>) -> Nonants {
    match &node.level {
      0 => panic!("attempted to bread node into 9x9 at level 0"),
      1 => panic!("attempted to bread node into 9x9 at level 1"),
      2 => panic!("attempted to bread node into 9x9 at level 2"),
      _ => (),
    };
    let c = node.get_children();
    let g = node.get_grand_children();
    Nonants {
      nw: Rc::clone(&c.nw),
      ne: Rc::clone(&c.ne),
      sw: Rc::clone(&c.sw),
      se: Rc::clone(&c.se),
      n_: self.join(g.nwne, g.nenw, Rc::clone(&g.nwse), Rc::clone(&g.nesw)),
      e_: self.join(Rc::clone(&g.nesw), g.nese, Rc::clone(&g.senw), g.sene),
      s_: self.join(Rc::clone(&g.swne), Rc::clone(&g.senw), g.swse, g.sesw),
      w_: self.join(g.nwsw, Rc::clone(&g.nwse), g.swnw, Rc::clone(&g.swne)),
      c_: self.join(g.nwse, g.nesw, g.swne, g.senw),
    }
  }

  //9個のノードを表したノナントを受け取って、そのノードを返す。ex.
  fn join_nonants(&mut self, nodes: Nonants) -> Rc<Node> {
    let nw_res = self.join(
      Rc::clone(&nodes.nw.get_children().se),
      Rc::clone(&nodes.n_.get_children().sw),
      Rc::clone(&nodes.w_.get_children().ne),
      Rc::clone(&nodes.c_.get_children().nw),
    );
    let ne_res = self.join(
      Rc::clone(&nodes.n_.get_children().se),
      Rc::clone(&nodes.ne.get_children().sw),
      Rc::clone(&nodes.c_.get_children().ne),
      Rc::clone(&nodes.e_.get_children().nw),
    );
    let sw_res = self.join(
      Rc::clone(&nodes.w_.get_children().se),
      Rc::clone(&nodes.c_.get_children().sw),
      Rc::clone(&nodes.sw.get_children().ne),
      Rc::clone(&nodes.s_.get_children().nw),
    );
    let se_res = self.join(
      Rc::clone(&nodes.c_.get_children().se),
      Rc::clone(&nodes.e_.get_children().sw),
      Rc::clone(&nodes.s_.get_children().ne),
      Rc::clone(&nodes.se.get_children().nw),
    );
    self.join(nw_res, ne_res, sw_res, se_res)
  }

  //ノードを一つ受け取って、ステップを一つ進め、一つレベルの低い中心部分ノードを返す。ex.4x4、Level２のノードを受け取った時、それを1x1のノードに分割して、それを元に中心部分2x2の次世代のノードを計算することができる。そして、その2x2ノードを返す。次元が増えても、その深さを一つ下げたノードを返却する。
  fn step(&mut self, node: Rc<Node>) -> Rc<Node> {
    if let Some(ref_to_node) = self.cache.step.get(&node) {
      return Rc::clone(ref_to_node);
    }
    let step = match &node.level {
      0 => panic!("atttempted to step a node with level 0"),
      1 => panic!("atttempted to step a node with level 1"),
      2 => {
        let g = node.get_grand_automata();
        let nw = simb3s23(
          g.nwse, g.nwnw, g.nwne, g.nenw, g.nesw, g.senw, g.swne, g.swnw, g.nwsw,
        );
        let ne = simb3s23(
          g.nesw, g.nwne, g.nenw, g.nene, g.nese, g.sene, g.senw, g.swne, g.nwse,
        );
        let sw = simb3s23(
          g.swne, g.nwsw, g.nwse, g.nesw, g.senw, g.sesw, g.swse, g.swsw, g.swnw,
        );
        let se = simb3s23(
          g.senw, g.nwse, g.nesw, g.nese, g.sene, g.sese, g.sesw, g.swse, g.swne,
        );
        let nw = self.make_automata(nw);
        let ne = self.make_automata(ne);
        let sw = self.make_automata(sw);
        let se = self.make_automata(se);
        self.join(nw, ne, sw, se)
      }
      _ => {
        let mut g9x9 = self.into_nonants(Rc::clone(&node));

        g9x9.nw = self.step(g9x9.nw);
        g9x9.ne = self.step(g9x9.ne);
        g9x9.sw = self.step(g9x9.sw);
        g9x9.se = self.step(g9x9.se);
        g9x9.n_ = self.step(g9x9.n_);
        g9x9.e_ = self.step(g9x9.e_);
        g9x9.s_ = self.step(g9x9.s_);
        g9x9.w_ = self.step(g9x9.w_);
        g9x9.c_ = self.step(g9x9.c_);

        self.join_nonants(g9x9)
      }
    };
    self.cache.step.insert(node, Rc::clone(&step));
    step
  }

  fn expand_empty_border(&mut self, node: Rc<Node>) -> Rc<Node> {
    let c = node.get_children();
    let e = self.empty(node.level - 1);
    let e = || Rc::clone(&e);
    let nw = self.join(e(), e(), e(), Rc::clone(&c.nw));
    let ne = self.join(e(), e(), Rc::clone(&c.ne), e());
    let sw = self.join(e(), Rc::clone(&c.sw), e(), e());
    let se = self.join(Rc::clone(&c.se), e(), e(), e());
    self.join(nw, ne, sw, se)
  }

  //次の世代に進める
  pub fn next_generation(&mut self) {
    let top = if let Some(top) = &self.top {
      Rc::clone(top)
    } else {
      return;
    };
    self.previous = Some(Rc::clone(&top));
    let next = match self.edge {
      Edge::Infinite => {
        let expanded = self.expand_empty_border(Rc::clone(&top));
        let expanded = self.expand_empty_border(Rc::clone(&expanded));
        let step = self.step(expanded);
        let g = step.get_grand_children();
        let boarder_population = step.population
          - g.nwse.population
          - g.nesw.population
          - g.swne.population
          - g.senw.population;
        if boarder_population == 0 {
          self.join(g.nwse, g.nesw, g.swne, g.senw)
        } else {
          step
        }
      }
      Edge::Torus => {
        let c = top.get_children();
        let nw = Rc::clone(&c.nw);
        let ne = Rc::clone(&c.ne);
        let sw = Rc::clone(&c.sw);
        let se = Rc::clone(&c.se);
        let inverted = self.join(se, sw, ne, nw);
        let inverted = || Rc::clone(&inverted);
        let expanded = self.join(inverted(), inverted(), inverted(), inverted());
        self.step(expanded)
      }
      Edge::Truncate => {
        let expanded = self.expand_empty_border(Rc::clone(&top));
        self.step(expanded)
      }
    };
    self.top = Some(next);
    self.generation += 1;
  }

  //オートマタのキャッシュを作るか、その生存状態のノード参照を返す
  fn make_automata(&mut self, a: Automata) -> Rc<Node> {
    match a {
      Automata::Dead => {
        if let Some(ref_to_node) = &self.cache.dead {
          Rc::clone(ref_to_node)
        } else {
          let mut state = DefaultHasher::new();
          a.hash(&mut state);
          let node = Rc::new(Node {
            level: 0,
            population: a as usize,
            children: None,
            hash: state.finish(),
          });
          self.cache.dead = Some(Rc::clone(&node));
          node
        }
      }
      Automata::Alive => {
        if let Some(ref_to_node) = &self.cache.alive {
          Rc::clone(ref_to_node)
        } else {
          let mut state = DefaultHasher::new();
          a.hash(&mut state);
          let node = Rc::new(Node {
            level: 0,
            population: a as usize,
            children: None,
            hash: state.finish(),
          });
          self.cache.alive = Some(Rc::clone(&node));
          node
        }
      }
    }
  }

  //座標リストからHashlifeを構築する。座標リストを４分割し、空の座標リストがあった時は、
  //そのリストはスキップすることで高速化している。
  pub fn from_points(points: &[(isize, isize)], edge: Edge) -> Self {
    let mut hashlife = Hashlife::new();
    hashlife.edge = edge;

    if points.is_empty() {
      hashlife.top = Some(hashlife.make_automata(Automata::Dead));
      return hashlife;
    }

    let min_x = points.iter().map(|(x, _)| *x).min().unwrap();
    let max_x = points.iter().map(|(x, _)| *x).max().unwrap();
    let min_y = points.iter().map(|(_, y)| *y).min().unwrap();
    let max_y = points.iter().map(|(_, y)| *y).max().unwrap();

    let width = (max_x - min_x).abs() + 1;
    let height = (max_y - min_y).abs() + 1;
    let max_dim = std::cmp::max(width, height) as f64;

    let level = if max_dim <= 1.0 {
      1
    } else {
      max_dim.log2().ceil() as usize
    };

    let root_x = min_x;
    let root_y = min_y;

    let points_vec = points.to_vec();

    let top_node = hashlife.construct_optimized(points_vec, root_x, root_y, level);

    hashlife.top = Some(top_node);
    hashlife
  }

  fn construct_optimized(
    &mut self,
    points: Vec<(isize, isize)>,
    x: isize,
    y: isize,
    level: usize,
  ) -> Rc<Node> {
    if points.is_empty() {
      return self.empty(level);
    }

    if level == 0 {
      return self.make_automata(Automata::Alive);
    }

    let half_size = 1_isize << (level - 1);
    let mid_x = x + half_size;
    let mid_y = y + half_size;

    let mut nw_pts = Vec::new();
    let mut ne_pts = Vec::new();
    let mut sw_pts = Vec::new();
    let mut se_pts = Vec::new();

    for p in points {
      let (px, py) = p;
      if py >= mid_y {
        if px < mid_x {
          nw_pts.push(p);
        } else {
          ne_pts.push(p);
        }
      } else {
        if px < mid_x {
          sw_pts.push(p);
        } else {
          se_pts.push(p);
        }
      }
    }

    let nw = self.construct_optimized(nw_pts, x, mid_y, level - 1);
    let ne = self.construct_optimized(ne_pts, mid_x, mid_y, level - 1);
    let sw = self.construct_optimized(sw_pts, x, y, level - 1);
    let se = self.construct_optimized(se_pts, mid_x, y, level - 1);

    self.join(nw, ne, sw, se)
  }

  //配列からhashlifeを構築する。
  pub fn from_array(buffer: Vec<u8>, width: usize, height: usize, edge: Edge) -> Self {
    assert_eq!(buffer.len(), width * height);

    let mut hashlife = Hashlife::new();

    hashlife.edge = edge;

    let left = -(width as isize / 2);
    let right = width as isize + left - 1;
    let bottom = -(height as isize / 2);
    let top = height as isize + bottom - 1;
    let bound = BoundingBox::from(top, bottom, left, right);

    let larger_length = *[width, height].iter().max().unwrap_or(&width) as f64;
    let size = larger_length.log2().ceil() as usize;

    if size == 0 {
      hashlife.top = Some(hashlife.make_automata(Automata::from(buffer[0] as usize)));
      return hashlife;
    }

    let params = ConstructionParameters {
      level: size,
      vector: &buffer,
      width,
      height,
      bound,
    };

    let nw = hashlife.construct(-1, 0, size - 1, &params);
    let ne = hashlife.construct(0, 0, size - 1, &params);
    let sw = hashlife.construct(-1, -1, size - 1, &params);
    let se = hashlife.construct(0, -1, size - 1, &params);
    let top = hashlife.join(nw, ne, sw, se);

    hashlife.top = Some(top);
    hashlife
  }

  //構築のための補助関数
  fn construct(
    &mut self,
    x: isize,
    y: isize,
    level: usize,
    params: &ConstructionParameters,
  ) -> Rc<Node> {
    if level == 0 {
      let bound = BoundingBox::new(x, y, level);
      if !bound.collides(&params.bound) {
        return self.empty(0);
      }
      let xidx = (x - params.bound.left) as usize;
      let yidx = params.height - 1 - (y - params.bound.bottom) as usize;
      let idx = params.width * yidx + xidx;
      let v = params.vector[idx];
      let a = Automata::from(v as usize);
      return self.make_automata(a);
    }

    let mut assemble = |dx, dy| {
      let bound = BoundingBox::new(x, y, level - 1);
      if bound.collides(&params.bound) {
        self.construct(x * 2 + dx, y * 2 + dy, level - 1, &params)
      } else {
        self.empty(level - 1)
      }
    };

    let nw = assemble(0, 1);
    let ne = assemble(1, 1);
    let sw = assemble(0, 0);
    let se = assemble(1, 0);

    self.join(nw, ne, sw, se)
  }

  //任意深さの空ノードを返す関数
  fn empty(&mut self, level: usize) -> Rc<Node> {
    if level == 0 {
      return self.make_automata(Automata::Dead);
    }
    let child = self.empty(level - 1);
    let children = Children {
      nw: Rc::clone(&child),
      ne: Rc::clone(&child),
      sw: Rc::clone(&child),
      se: Rc::clone(&child),
    };
    let hash = calculate_hash(&children);
    if let Some(ref_to_node) = self.cache.join.get(&hash) {
      return Rc::clone(ref_to_node);
    };
    let empty = Rc::new(Node {
      level,
      population: 0,
      children: Some(children),
      hash,
    });
    self.cache.join.insert(hash, Rc::clone(&empty));
    empty
  }

  //getの補助関数
  fn get_node_with(
    &self,
    x: isize,
    y: isize,
    positions: &Vec<(isize, isize)>,
    node: Rc<Node>,
  ) -> Automata {
    if node.level == 0 {
      return node.as_automata();
    }
    let position = positions[node.level - 1];
    let nw = (x * 2, y * 2 + 1);
    let ne = (x * 2 + 1, y * 2 + 1);
    let sw = (x * 2, y * 2);
    let se = (x * 2 + 1, y * 2);
    let children = node.get_children();
    if position == nw {
      return self.get_node_with(nw.0, nw.1, positions, Rc::clone(&children.nw));
    } else if position == ne {
      return self.get_node_with(ne.0, ne.1, positions, Rc::clone(&children.ne));
    } else if position == sw {
      return self.get_node_with(sw.0, sw.1, positions, Rc::clone(&children.sw));
    } else if position == se {
      return self.get_node_with(se.0, se.1, positions, Rc::clone(&children.se));
    } else {
      panic!("invalid coordinate calculated");
    }
  }

  //任意座標の生死状態を取得する関数
  pub fn get(&self, x: isize, y: isize) -> Option<Automata> {
    let top = if let Some(top) = self.top.as_ref() {
      Rc::clone(top)
    } else {
      return None;
    };
    let mut positions = Vec::with_capacity(top.level);
    let mut xx = x;
    let mut yy = y;
    for _ in 0..top.level {
      positions.push((xx, yy));
      xx = xx.div_euclid(2);
      yy = yy.div_euclid(2);
    }
    let children = top.get_children();

    if y < 0 {
      if x < 0 {
        Some(self.get_node_with(-1, -1, &positions, Rc::clone(&children.sw)))
      } else {
        Some(self.get_node_with(0, -1, &positions, Rc::clone(&children.se)))
      }
    } else {
      if x < 0 {
        Some(self.get_node_with(-1, 0, &positions, Rc::clone(&children.nw)))
      } else {
        Some(self.get_node_with(0, 0, &positions, Rc::clone(&children.ne)))
      }
    }
  }

  //現在の世代を返す関数
  pub fn get_generation(&self) -> usize {
    self.generation
  }
}

impl Node {
  fn get_children(&self) -> &Children {
    &self.children.as_ref().unwrap()
  }

  fn get_grand_children(&self) -> GrandChildren {
    let err1 = "unable to unwrap child (and expecting grand-children)";
    let err2 = "unable to unwrap grand-children";
    GrandChildren {
      nwnw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .nw
          .children
          .as_ref()
          .expect(err2)
          .nw,
      ),
      nwne: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .nw
          .children
          .as_ref()
          .expect(err2)
          .ne,
      ),
      nwsw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .nw
          .children
          .as_ref()
          .expect(err2)
          .sw,
      ),
      nwse: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .nw
          .children
          .as_ref()
          .expect(err2)
          .se,
      ),
      nenw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .ne
          .children
          .as_ref()
          .expect(err2)
          .nw,
      ),
      nene: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .ne
          .children
          .as_ref()
          .expect(err2)
          .ne,
      ),
      nesw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .ne
          .children
          .as_ref()
          .expect(err2)
          .sw,
      ),
      nese: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .ne
          .children
          .as_ref()
          .expect(err2)
          .se,
      ),
      swnw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .sw
          .children
          .as_ref()
          .expect(err2)
          .nw,
      ),
      swne: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .sw
          .children
          .as_ref()
          .expect(err2)
          .ne,
      ),
      swsw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .sw
          .children
          .as_ref()
          .expect(err2)
          .sw,
      ),
      swse: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .sw
          .children
          .as_ref()
          .expect(err2)
          .se,
      ),
      senw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .se
          .children
          .as_ref()
          .expect(err2)
          .nw,
      ),
      sene: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .se
          .children
          .as_ref()
          .expect(err2)
          .ne,
      ),
      sesw: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .se
          .children
          .as_ref()
          .expect(err2)
          .sw,
      ),
      sese: Rc::clone(
        &self
          .children
          .as_ref()
          .expect(err1)
          .se
          .children
          .as_ref()
          .expect(err2)
          .se,
      ),
    }
  }

  fn get_grand_automata(&self) -> GrandAutomata {
    if self.level != 2 {
      panic!("node must be at level 2 to get automatas");
    }
    let grand_children = self.get_grand_children();
    GrandAutomata {
      nwnw: grand_children.nwnw.as_automata(),
      nwne: grand_children.nwne.as_automata(),
      nwsw: grand_children.nwsw.as_automata(),
      nwse: grand_children.nwse.as_automata(),
      nenw: grand_children.nenw.as_automata(),
      nene: grand_children.nene.as_automata(),
      nesw: grand_children.nesw.as_automata(),
      nese: grand_children.nese.as_automata(),
      swnw: grand_children.swnw.as_automata(),
      swne: grand_children.swne.as_automata(),
      swsw: grand_children.swsw.as_automata(),
      swse: grand_children.swse.as_automata(),
      senw: grand_children.senw.as_automata(),
      sene: grand_children.sene.as_automata(),
      sesw: grand_children.sesw.as_automata(),
      sese: grand_children.sese.as_automata(),
    }
  }

  fn as_automata(&self) -> Automata {
    Automata::from(self.population)
  }

  fn from_automata(cell: Automata) -> Node {
    let mut state = DefaultHasher::new();
    cell.hash(&mut state);
    Node {
      level: 0,
      population: cell as usize,
      children: None,
      hash: state.finish(),
    }
  }

  fn as_array(&self) -> Vec<Vec<Automata>> {
    if self.level == 0 {
      return vec![vec![self.as_automata()]];
    }
    let children = self.get_children();
    let nw = children.nw.as_array();
    let ne = children.ne.as_array();
    let sw = children.sw.as_array();
    let se = children.se.as_array();
    let top = nw
      .into_iter()
      .zip(ne.into_iter())
      .map(|(left, right)| {
        let mut result = Vec::with_capacity(left.len() + right.len());
        result.extend(left);
        result.extend(right);
        result
      })
      .collect::<Vec<Vec<Automata>>>();
    let bottom = sw
      .into_iter()
      .zip(se.into_iter())
      .map(|(left, right)| {
        let mut result = Vec::with_capacity(left.len() + right.len());
        result.extend(left);
        result.extend(right);
        result
      })
      .collect::<Vec<Vec<Automata>>>();
    let mut rows = Vec::with_capacity(top.len() + bottom.len());
    rows.extend(top);
    rows.extend(bottom);
    rows
  }
}

impl Hash for Node {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.hash.hash(state);
  }
}

impl Children {
  fn from(nw: &Rc<Node>, ne: &Rc<Node>, sw: &Rc<Node>, se: &Rc<Node>) -> Self {
    Self {
      nw: Rc::clone(nw),
      ne: Rc::clone(ne),
      sw: Rc::clone(sw),
      se: Rc::clone(se),
    }
  }
}

fn calculate_hash(children: &Children) -> u64 {
  let mut state = DefaultHasher::new();
  children.hash(&mut state);
  state.finish()
}

fn simb3s23(
  center: Automata,
  nw: Automata,
  n: Automata,
  ne: Automata,
  w: Automata,
  e: Automata,
  sw: Automata,
  s: Automata,
  se: Automata,
) -> Automata {
  let neighbors = (nw as u8)
    + (n as u8)
    + (ne as u8)
    + (w as u8)
    + (e as u8)
    + (sw as u8)
    + (s as u8)
    + (se as u8);

  match (center, neighbors) {
    (Automata::Alive, 2) | (Automata::Alive, 3) => Automata::Alive,
    (Automata::Dead, 3) => Automata::Alive,
    _ => Automata::Dead,
  }
}

fn main() {}
