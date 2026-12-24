use fnv::{FnvBuildHasher, FnvHashMap};
use std::{
  collections::{HashMap, HashSet, hash_map::Entry},
  fmt::{Debug, Display},
};

pub struct BoundingBox {
  pub min_x: i32,
  pub max_x: i32,
  pub min_y: i32,
  pub max_y: i32,
  // Convenience, trivially calculated from the above
  pub width: usize,
  pub height: usize,
}

pub fn to_key(x: i32, y: i32) -> u64 {
  let xu = x as u32;
  let yu = y as u32;
  ((xu as u64) << 32) + (yu as u64)
}

pub fn to_key3(x: i32, y: i32, z: i32) -> u128 {
  let xu = x as u32;
  let yu = y as u32;
  let zu = z as u32;
  ((xu as u128) << 64) + ((yu as u128) << 32) + (zu as u128)
}

pub fn to_key4(x: i32, y: i32, z: i32, w: i32) -> u128 {
  let xu = x as u32;
  let yu = y as u32;
  let zu = z as u32;
  let wu = w as u32;
  ((xu as u128) << 96) + ((yu as u128) << 64) + ((zu as u128) << 32) + (wu as u128)
}

pub fn from_key(k: u64) -> (i32, i32) {
  let x = (k >> 32) as u32;
  let y = k as u32;
  (x as i32, y as i32)
}

pub fn from_key3(k: u128) -> (i32, i32, i32) {
  let x = (k >> 64) as u32;
  let y = ((k >> 32) & 0xFFFFFFFF) as u32;
  let z = k as u32;
  (x as i32, y as i32, z as i32)
}

pub fn from_key4(k: u128) -> (i32, i32, i32, i32) {
  let x = (k >> 96) as u32;
  let y = ((k >> 64) & 0xFFFFFFFF) as u32;
  let z = ((k >> 32) & 0xFFFFFFFF) as u32;
  let w = k as u32;
  (x as i32, y as i32, z as i32, w as i32)
}

#[derive(Clone, PartialEq)]
pub struct Infinite2dSet {
  state: HashSet<u64, FnvBuildHasher>,
}

impl Infinite2dSet {
  pub fn new(capacity: usize) -> Infinite2dSet {
    Infinite2dSet {
      state: HashSet::with_capacity_and_hasher(capacity, FnvBuildHasher::default()),
    }
  }

  pub fn from_input_lines(lines: &[String], transformer: impl Fn(char) -> bool) -> Infinite2dSet {
    assert!(
      !lines.is_empty(),
      "Infinite2dSet::from_input_lines expects at least one line"
    );
    let h = lines.len();
    let w = lines[0].len();
    let mut set = Infinite2dSet::new(w * h);
    for (y, row) in lines.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        if transformer(c) {
          set.insert(x as i32, y as i32);
        }
      }
    }
    set
  }

  pub fn len(&self) -> usize {
    self.state.len()
  }

  pub fn is_empty(&self) -> bool {
    self.state.is_empty()
  }

  pub fn contains(&self, x: i32, y: i32) -> bool {
    self.state.contains(&to_key(x, y))
  }

  pub fn insert(&mut self, x: i32, y: i32) -> bool {
    self.state.insert(to_key(x, y))
  }

  pub fn remove(&mut self, x: i32, y: i32) -> bool {
    self.state.remove(&to_key(x, y))
  }

  pub fn toggle(&mut self, x: i32, y: i32) -> bool {
    let k = to_key(x, y);
    let is_present = self.state.contains(&k);
    if is_present {
      self.state.remove(&k)
    } else {
      self.state.insert(k)
    }
  }

  pub fn keys(&self) -> impl Iterator<Item = (i32, i32)> + use<'_> {
    self.state.iter().map(|k| from_key(*k))
  }

  pub fn bounding_box(&self) -> BoundingBox {
    let mut min_x = 0;
    let mut max_x = 0;
    let mut min_y = 0;
    let mut max_y = 0;
    for (x, y) in self.keys() {
      min_x = min_x.min(x);
      max_x = max_x.max(x);
      min_y = min_y.min(y);
      max_y = max_y.max(y);
    }
    BoundingBox {
      min_x,
      max_x,
      min_y,
      max_y,
      width: (min_x.abs_diff(max_x) + 1) as usize,
      height: (min_y.abs_diff(max_y) + 1) as usize,
    }
  }
}
impl FromIterator<(i32, i32)> for Infinite2dSet {
  fn from_iter<T: IntoIterator<Item = (i32, i32)>>(iter: T) -> Self {
    let mut set = Infinite2dSet::new(1);
    for (x, y) in iter.into_iter() {
      set.insert(x, y);
    }
    set
  }
}

impl Display for Infinite2dSet {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let bounds = self.bounding_box();
    writeln!(
      f,
      "Infinite2dSet, {}×{}, x ranging {}..={} and y ranging {}..={}, with {} entries",
      bounds.width,
      bounds.height,
      bounds.min_x,
      bounds.max_x,
      bounds.min_y,
      bounds.max_y,
      self.len()
    )
  }
}

impl Debug for Infinite2dSet {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let bounds = self.bounding_box();
    writeln!(
      f,
      "Infinite2dSet, {}×{}, x ranging {}..={} and y ranging {}..={}",
      bounds.width, bounds.height, bounds.min_x, bounds.max_x, bounds.min_y, bounds.max_y
    )?;
    for y in bounds.min_y..=bounds.max_y {
      for x in bounds.min_x..=bounds.max_x {
        write!(f, "{}", if self.contains(x, y) { '#' } else { '.' })?;
      }
      writeln!(f, "")?;
    }
    Ok(())
  }
}

#[derive(Clone, PartialEq)]
pub struct Infinite3dSet {
  state: HashSet<u128, FnvBuildHasher>,
}

impl Infinite3dSet {
  pub fn new(capacity: usize) -> Infinite3dSet {
    Infinite3dSet {
      state: HashSet::with_capacity_and_hasher(capacity, FnvBuildHasher::default()),
    }
  }

  pub fn from_input_layer0(lines: &[String], transformer: impl Fn(char) -> bool) -> Infinite3dSet {
    assert!(
      !lines.is_empty(),
      "Infinite3dSet::from_input_layer0 expects at least one line"
    );
    // Initial capacity assumes one flat layer (2020 Day 17) until we need something more advanced
    let h = lines.len();
    let w = lines[0].len();
    let mut set = Infinite3dSet::new(w * h);
    for (y, row) in lines.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        if transformer(c) {
          set.insert(x as i32, y as i32, 0);
        }
      }
    }
    set
  }

  pub fn len(&self) -> usize {
    self.state.len()
  }

  pub fn is_empty(&self) -> bool {
    self.state.is_empty()
  }

  pub fn contains(&self, x: i32, y: i32, z: i32) -> bool {
    self.state.contains(&to_key3(x, y, z))
  }

  pub fn insert(&mut self, x: i32, y: i32, z: i32) -> bool {
    self.state.insert(to_key3(x, y, z))
  }

  pub fn remove(&mut self, x: i32, y: i32, z: i32) -> bool {
    self.state.remove(&to_key3(x, y, z))
  }

  pub fn toggle(&mut self, x: i32, y: i32, z: i32) -> bool {
    let k = to_key3(x, y, z);
    let is_present = self.state.contains(&k);
    if is_present {
      self.state.remove(&k)
    } else {
      self.state.insert(k)
    }
  }

  pub fn keys(&self) -> impl Iterator<Item = (i32, i32, i32)> + use<'_> {
    self.state.iter().map(|k| from_key3(*k))
  }
}
impl FromIterator<(i32, i32, i32)> for Infinite3dSet {
  fn from_iter<T: IntoIterator<Item = (i32, i32, i32)>>(iter: T) -> Self {
    let mut set = Infinite3dSet::new(1);
    for (x, y, z) in iter.into_iter() {
      set.insert(x, y, z);
    }
    set
  }
}

#[derive(Clone, PartialEq)]
pub struct Infinite4dSet {
  state: HashSet<u128, FnvBuildHasher>,
}

impl Infinite4dSet {
  pub fn new(capacity: usize) -> Infinite4dSet {
    Infinite4dSet {
      state: HashSet::with_capacity_and_hasher(capacity, FnvBuildHasher::default()),
    }
  }

  pub fn from_input_layer0(lines: &[String], transformer: impl Fn(char) -> bool) -> Infinite4dSet {
    assert!(
      !lines.is_empty(),
      "Infinite4dSet::from_input_layer0 expects at least one line"
    );
    // Initial capacity assumes one flat layer (2020 Day 17) until we need something more advanced
    let h = lines.len();
    let w = lines[0].len();
    let mut set = Infinite4dSet::new(w * h);
    for (y, row) in lines.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        if transformer(c) {
          set.insert(x as i32, y as i32, 0, 0);
        }
      }
    }
    set
  }

  pub fn len(&self) -> usize {
    self.state.len()
  }

  pub fn is_empty(&self) -> bool {
    self.state.is_empty()
  }

  pub fn contains(&self, x: i32, y: i32, z: i32, w: i32) -> bool {
    self.state.contains(&to_key4(x, y, z, w))
  }

  pub fn insert(&mut self, x: i32, y: i32, z: i32, w: i32) -> bool {
    self.state.insert(to_key4(x, y, z, w))
  }

  pub fn remove(&mut self, x: i32, y: i32, z: i32, w: i32) -> bool {
    self.state.remove(&to_key4(x, y, z, w))
  }

  pub fn toggle(&mut self, x: i32, y: i32, z: i32, w: i32) -> bool {
    let k = to_key4(x, y, z, w);
    let is_present = self.state.contains(&k);
    if is_present {
      self.state.remove(&k)
    } else {
      self.state.insert(k)
    }
  }

  pub fn keys(&self) -> impl Iterator<Item = (i32, i32, i32, i32)> + use<'_> {
    self.state.iter().map(|k| from_key4(*k))
  }
}
impl FromIterator<(i32, i32, i32, i32)> for Infinite4dSet {
  fn from_iter<T: IntoIterator<Item = (i32, i32, i32, i32)>>(iter: T) -> Self {
    let mut set = Infinite4dSet::new(1);
    for (x, y, z, w) in iter.into_iter() {
      set.insert(x, y, z, w);
    }
    set
  }
}

#[derive(Clone, PartialEq)]
pub struct Infinite2dGrid<V>
where
  V: Clone + PartialEq,
{
  state: HashMap<u64, V, FnvBuildHasher>,
}

impl<V: Clone + PartialEq> Infinite2dGrid<V> {
  pub fn new(capacity: usize) -> Infinite2dGrid<V> {
    Infinite2dGrid {
      state: FnvHashMap::with_capacity_and_hasher(capacity, FnvBuildHasher::default()),
    }
  }

  pub fn from_input_lines(lines: &[String], transformer: impl Fn(char) -> V) -> Infinite2dGrid<V> {
    assert!(
      !lines.is_empty(),
      "Infinite2dGrid::from_input_lines expects at least one line"
    );
    let h = lines.len();
    let w = lines[0].len();
    let mut grid = Infinite2dGrid::new(w * h);
    for (y, row) in lines.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        grid.insert(x as i32, y as i32, transformer(c));
      }
    }
    grid
  }

  pub fn contains_key(&self, x: i32, y: i32) -> bool {
    self.state.contains_key(&to_key(x, y))
  }

  pub fn get(&self, x: i32, y: i32) -> Option<&V> {
    self.state.get(&to_key(x, y))
  }

  pub fn get_or_default<'a>(&'a self, x: i32, y: i32, default: &'a V) -> &'a V {
    self.get(x, y).unwrap_or(default)
  }

  pub fn get_or_insert_with<F>(&mut self, x: i32, y: i32, create_default: F) -> &V
  where
    F: FnOnce() -> V,
  {
    self
      .state
      .entry(to_key(x, y))
      .or_insert_with(create_default)
  }

  pub fn insert(&mut self, x: i32, y: i32, v: V) -> Option<V> {
    self.state.insert(to_key(x, y), v)
  }

  pub fn set_action(&mut self, x: i32, y: i32, action: fn(Option<&V>) -> Option<V>) {
    let existing = self.get(x, y);
    let next = action(existing);
    if let Some(next) = next {
      self.state.insert(to_key(x, y), next);
    } else {
      self.state.remove(&to_key(x, y));
    }
  }

  pub fn remove(&mut self, x: i32, y: i32) -> Option<V> {
    self.state.remove(&to_key(x, y))
  }

  pub fn keys(&self) -> impl Iterator<Item = (i32, i32)> + use<'_, V> {
    self.state.keys().map(|k| from_key(*k))
  }

  pub fn values(&self) -> impl Iterator<Item = &V> {
    self.state.values()
  }

  pub fn entry(&mut self, x: i32, y: i32) -> Entry<'_, u64, V> {
    self.state.entry(to_key(x, y))
  }

  pub fn entries(&self) -> impl Iterator<Item = (i32, i32, &V)> {
    self.state.iter().map(|(k, v)| {
      let (x, y) = from_key(*k);
      (x, y, v)
    })
  }

  pub fn len(&self) -> usize {
    self.state.len()
  }

  pub fn bounding_box(&self) -> BoundingBox {
    let mut min_x = 0;
    let mut max_x = 0;
    let mut min_y = 0;
    let mut max_y = 0;
    for (x, y) in self.keys() {
      min_x = min_x.min(x);
      max_x = max_x.max(x);
      min_y = min_y.min(y);
      max_y = max_y.max(y);
    }
    BoundingBox {
      min_x,
      max_x,
      min_y,
      max_y,
      width: (min_x.abs_diff(max_x) + 1) as usize,
      height: (min_y.abs_diff(max_y) + 1) as usize,
    }
  }

  pub fn is_empty(&self) -> bool {
    self.state.is_empty()
  }
}

impl<V: Clone + PartialEq> FromIterator<((i32, i32), V)> for Infinite2dGrid<V> {
  fn from_iter<T: IntoIterator<Item = ((i32, i32), V)>>(iter: T) -> Self {
    let mut grid = Infinite2dGrid::new(1);
    for ((x, y), v) in iter.into_iter() {
      grid.insert(x, y, v);
    }
    grid
  }
}

// The `.entries` method returns this; enable building from such an iterator for convenience
impl<'a, V: Clone + PartialEq> FromIterator<(i32, i32, &'a V)> for Infinite2dGrid<V> {
  fn from_iter<T: IntoIterator<Item = (i32, i32, &'a V)>>(iter: T) -> Self {
    let mut grid = Infinite2dGrid::new(1);
    for (x, y, v) in iter.into_iter() {
      grid.insert(x, y, v.clone());
    }
    grid
  }
}

impl<V: Clone + PartialEq> Display for Infinite2dGrid<V> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let bounds = self.bounding_box();
    writeln!(
      f,
      "Infinite2dGrid, {}×{}, x ranging {}..={} and y ranging {}..={}, with {} entries",
      bounds.width,
      bounds.height,
      bounds.min_x,
      bounds.max_x,
      bounds.min_y,
      bounds.max_y,
      self.len()
    )
  }
}

impl<V> Debug for Infinite2dGrid<V>
where
  V: Clone + PartialEq + Debug + Default,
{
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let bounds = self.bounding_box();
    writeln!(
      f,
      "Infinite2dGrid, {}×{}, x ranging {}..={} and y ranging {}..={}",
      bounds.width, bounds.height, bounds.min_x, bounds.max_x, bounds.min_y, bounds.max_y
    )?;
    for y in bounds.min_y..=bounds.max_y {
      for x in bounds.min_x..=bounds.max_x {
        write!(f, "{:?}", self.get(x, y).cloned().unwrap_or_default())?;
      }
      writeln!(f, "")?;
    }
    Ok(())
  }
}
