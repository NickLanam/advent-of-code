use advent_lib::runner::{Day, PartId};
use anyhow::{Result, bail};

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<(usize, [bool; 100])>;

#[derive(PartialEq, Eq, Clone, Copy)]
struct Tile {
  /// 16 bit ID, 2 bits for rotation, 1 bit for flipping, 9 unused bits, then 100 boolean cells.
  /// Only the rotation and flip bits change between representations, the transforms are applied
  /// when reading a row or column (changing what gets read), rather than mutating the original.
  state: u128,
  /// For speed, we pre-compute a single 90° clockwise rotation so that we get sequential runs
  /// of bits in the state for whatever row/col we're trying to read, and the most work we'll need
  /// to do on it is a bit reversal to orient things correctly.
  /// As with state, the low 100 bits store the entire tile data.
  cw: u128,
}
impl Tile {
  fn from_parsed((id, init): &(usize, [bool; 100])) -> Tile {
    let mut state = (*id as u16 as u128) << 112;
    let mut cw: u128 = 0;
    for (i, bit) in init.iter().enumerate() {
      // We store the grid as-is in the low 100 bits of `state`.
      // We also store it rotated 90° clockwise in the low 100 bits of `cw`,
      // to make the row/column retrieval more efficient.
      let base_x = i % 10;
      let base_y = i / 10;
      let cw_x = 9 - base_y;
      let cw_y = base_x;
      let cw_i = cw_x + (10 * cw_y);
      if *bit {
        state |= 0b1 << (99 - i);
        cw |= 0b1 << (99 - cw_i);
      }
    }
    Tile { state, cw }
  }

  fn get_id(&self) -> usize {
    (self.state >> 112) as usize
  }

  /// How many 90° clockwise rotations (0..=3) are applied (happens after flipping)
  fn get_rotation(&self) -> u8 {
    ((self.state >> 110) & 0b11) as u8
  }

  /// Whether a horizontal flip is applied (happens before rotation)
  fn get_flipped(&self) -> bool {
    ((self.state >> 109) & 0b1) == 0b1
  }

  #[allow(unused)]
  fn with_flipped(&self) -> Tile {
    let state = self.state ^ (0b1 << 109);
    Tile { state, cw: self.cw }
  }

  #[allow(unused)]
  fn with_cw_rotation(&self) -> Tile {
    // Rotation is in the 17th and 18th most significant bits, so mask that out.
    let state_without_rotation = self.state & 0xFFFF_3FFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF;
    let new_rotation = ((self.get_rotation() + 1) % 4) as u128;
    let state = state_without_rotation | (new_rotation << 110);
    Tile { state, cw: self.cw }
  }

  // There are 4 cardinal rotations, and 4 more if the object is mirrored.
  // Note that a vertical mirror is the same as rotating, flipping, then rotating back,
  // so it'd be redundant to consider those separately. There are only 8 unique states.
  fn all_transforms(&self) -> Vec<Tile> {
    // The 8 unique states are encoded in a run of 3 bits (17th-19th most significant, after the 16-bit ID).
    // So, a simple loop gets the job done here!
    let masked = self.state & 0xFFFF_1FFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF;
    (0_u128..8)
      .map(|transformation| masked | (transformation << 109))
      .map(|state| Tile { state, cw: self.cw })
      .collect()
  }

  /// Get the 10 bits (read left-to-right) of what ends up being the north edge of
  /// this tile after any transformations would be applied.
  fn top_edge(&self) -> u16 {
    match (self.get_rotation(), self.get_flipped()) {
      // No flip, no rotation: first 10 bits of state
      (0, false) => ((self.state >> 90) & 0x03FF) as u16,
      // Flipped horizontally, no rotation: first 10 bits of state, reversed
      (0, true) => (((self.state >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // Single clockwise rotation: first 10 bits of cw
      (1, false) => ((self.cw >> 90) & 0x03FF) as u16,
      // Flipped, single clockwise rotation: last 10 bits of cw
      (1, true) => (self.cw & 0x03FF) as u16,
      // No flip, 180° rotation: last 10 bits of state, reversed
      (2, false) => ((self.state & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped, 180° rotation: last 10 bits of state
      (2, true) => (self.state & 0x03FF) as u16,
      // No flip, 270° rotation: last 10 bits of cw, reversed
      (3, false) => ((self.cw & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped, 270° rotation: first 10 bits of cw, reversed
      (3, true) => (((self.cw >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      _ => {
        unreachable!("Rotation should not be outside of 0..=3");
      }
    }
  }

  /// Get the 10 bits (read top-to-bottom) of what ends up being the east edge of
  /// this tile after any transformations would be applied.
  fn right_edge(&self) -> u16 {
    match (self.get_rotation(), self.get_flipped()) {
      // No flip, no rotation: last 10 bits of cw, reversed
      (0, false) => ((self.cw & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped horizontally, no rotation: first 10 bits of cw, reversed
      (0, true) => (((self.cw >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // Single clockwise rotation: first 10 bits of state
      (1, false) => ((self.state >> 90) & 0x03FF) as u16,
      // Flipped, single clockwise rotation: first 10 bits of state, reversed
      (1, true) => (((self.state >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // No flip, 180° rotation: first 10 bits of cw
      (2, false) => ((self.cw >> 90) & 0x03FF) as u16,
      // Flipped, 180° rotation: last 10 bits of cw
      (2, true) => (self.cw & 0x03FF) as u16,
      // No flip, 270° rotation: last 10 bits of state, reversed
      (3, false) => ((self.state & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped, 270° rotation: last 10 bits of state
      (3, true) => (self.state & 0x03FF) as u16,
      _ => {
        unreachable!("Rotation should not be outside of 0..=3");
      }
    }
  }

  /// Get the 10 bits (read left-to-right) of what ends up being the south edge of
  /// this tile after any transformations would be applied.
  fn bottom_edge(&self) -> u16 {
    match (self.get_rotation(), self.get_flipped()) {
      // No flip, no rotation: last 10 bits of state
      (0, false) => (self.state & 0x03FF) as u16,
      // Flipped horizontally, no rotation: last 10 bits of state, reversed
      (0, true) => ((self.state & 0x03FF) as u16).reverse_bits() >> 6,
      // Single clockwise rotation: last 10 bits of cw
      (1, false) => (self.cw & 0x03FF) as u16,
      // Flipped, single clockwise rotation: first 10 bits of cw
      (1, true) => ((self.cw >> 90) & 0x03FF) as u16,
      // No flip, 180° rotation: first 10 bits of state, reversed
      (2, false) => (((self.state >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped, 180° rotation: first 10 bits of state
      (2, true) => ((self.state >> 90) & 0x03FF) as u16,
      // No flip, 270° rotation: first 10 bits of cw, reversed
      (3, false) => (((self.cw >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped, 270° rotation: last 10 bits of cw, reversed
      (3, true) => ((self.cw & 0x03FF) as u16).reverse_bits() >> 6,
      _ => {
        unreachable!("Rotation should not be outside of 0..=3");
      }
    }
  }

  /// Get the 10 bits (read top-to-bottom) of what ends up being the west edge of
  /// this tile after any transformations would be applied.
  fn left_edge(&self) -> u16 {
    match (self.get_rotation(), self.get_flipped()) {
      // No flip, no rotation: first 10 bits of cw, reversed
      (0, false) => (((self.cw >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped horizontally, no rotation: last 10 bits of cw, reversed
      (0, true) => ((self.cw & 0x03FF) as u16).reverse_bits() >> 6,
      // Single clockwise rotation: last 10 bits of state
      (1, false) => (self.state & 0x03FF) as u16,
      // Flipped, single clockwise rotation: last 10 bits of state, reversed
      (1, true) => ((self.state & 0x03FF) as u16).reverse_bits() >> 6,
      // No flip, 180° rotation: last 10 bits of cw
      (2, false) => (self.cw & 0x03FF) as u16,
      // Flipped, 180° rotation: first 10 bits of cw
      (2, true) => ((self.cw >> 90) & 0x03FF) as u16,
      // No flip, 270° rotation: first 10 bits of state, reversed
      (3, false) => (((self.state >> 90) & 0x03FF) as u16).reverse_bits() >> 6,
      // Flipped, 270° rotation: first 10 bits of state
      (3, true) => ((self.state >> 90) & 0x03FF) as u16,
      _ => {
        unreachable!("Rotation should not be outside of 0..=3");
      }
    }
  }

  /// After considering flips and rotations, is the cell at the given coordinate true or false?
  /// Doing this is slow and defeats the purpose of all the optimizations of part 1, but part 2
  /// is significantly easier to write with this.
  fn get(&self, in_x: usize, in_y: usize) -> bool {
    assert!(in_x <= 9 && in_y <= 9, "Coordinates out of bounds");
    let (x, y) = match (self.get_rotation(), self.get_flipped()) {
      (0, false) => (in_x, in_y),
      (0, true) => (9 - in_x, in_y),
      (1, false) => (in_y, 9 - in_x),
      (1, true) => (9 - in_y, 9 - in_x),
      (2, false) => (9 - in_x, 9 - in_y),
      (2, true) => (in_x, 9 - in_y),
      (3, false) => (9 - in_y, in_x),
      (3, true) => (in_y, in_x),
      _ => {
        unreachable!("Rotation should not be outside of 0..=3");
      }
    };
    ((self.state >> (99 - (x + (y * 10)))) & 0b1) != 0
  }
}

impl std::fmt::Debug for Tile {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    writeln!(
      f,
      "Tile {}: (Rotation: {}, Flipped: {})",
      self.get_id(),
      self.get_rotation(),
      self.get_flipped(),
    )?;
    for y in 0..10 {
      write!(f, "  ")?;
      for x in 0..10 {
        let i = 99 - (x + (y * 10));
        let is_set = (self.state >> i) & 0b1 == 0b1;
        write!(f, "{}", if is_set { '#' } else { '.' })?
      }
      writeln!(f)?;
    }
    writeln!(f)
  }
}

fn find_arrangement(init_tiles: &Parsed) -> Result<Vec<Tile>> {
  // TODO: This takes about 32ms for part 1, and part 2 relies on it, so my optimizations could be ... more optimal.
  let tiles: Vec<Tile> = init_tiles.iter().map(Tile::from_parsed).collect();

  let dim = (tiles.len() as f64).sqrt() as usize;
  assert!(
    dim * dim == tiles.len(),
    "Number of tiles, {} is not a square number",
    tiles.len()
  );

  // Non-memoized basic DFS, aborting a path that cannot continue.
  // Since a Tile is just two u128's, we'll store a list splitting what's taken and what's not for a path,
  // to speed up processing of potential additions.
  let mut frontier: Vec<(Vec<Tile>, Vec<Tile>)> = vec![(vec![], tiles.clone())];
  while let Some((taken, remaining)) = frontier.pop() {
    let slot = taken.len();
    if slot == tiles.len() {
      return Ok(taken);
    }

    // Okay, there are possible remaining tiles. For each one, and each transform thereof, check if
    // if can fit into the next slot. If it can, push that updated path to the frontier. Otherwise, skip it.
    for (ri, rem) in remaining.iter().enumerate() {
      for t in rem.all_transforms() {
        // This tile's top edge needs to match the bottom edge of the tile above, if present
        if slot > dim && taken[slot - dim].bottom_edge() != t.top_edge() {
          continue;
        }

        // This tile's left edge needs to match the right edge of the tile to the left, if present
        if slot % dim > 0 && taken[slot - 1].right_edge() != t.left_edge() {
          continue;
        }

        // This one fits, so it enters the frontier.
        let mut next_taken = taken.clone();
        next_taken.push(t);
        let mut next_remaining = remaining.clone();
        next_remaining.remove(ri);
        frontier.push((next_taken, next_remaining));
      }
    }
  }

  // If we get here, there was no permutation of all tiles that lines up as desired.
  bail!("Failed to find a solution!");
}

/// Part 2 involves actually inspecting the grid that we didn't need to build in part 1.
/// This builds the grid so that count_monsters has less math to do.
fn build_part2_image(dim: usize, arrangement: &[Tile]) -> Vec<Vec<bool>> {
  let mut assembled: Vec<Vec<bool>> = vec![vec![false; dim * 8]; dim * 8];
  for ty in 0..dim {
    for tx in 0..dim {
      let t = arrangement[tx + dim * ty];
      for inner_y in 1..=8 {
        for inner_x in 1..=8 {
          let is_set = t.get(inner_x, inner_y);
          let x_asm = tx * 8 + inner_x - 1;
          let y_asm = ty * 8 + inner_y - 1;
          assembled[y_asm][x_asm] = is_set;
        }
      }
    }
  }
  assembled
}

/// With the image from build_part2_image, check all 8 flip/rotation permutations of the entire image
/// for the sea monster pattern. There are no overlaps to deal with.
/// The first permutation that has at least one sea monster pattern is guaranteed to be the only one.
fn count_monsters(assembled: Vec<Vec<bool>>) -> Result<usize> {
  // Helper method to transform the coordinates we're looking at rather than the grid itself.
  let get_asm = |rot: u8, flipped: bool, in_x: usize, in_y: usize| -> bool {
    let dim_asm = assembled.len() - 1;
    let (x, y) = match (rot, flipped) {
      (0, false) => (in_x, in_y),
      (0, true) => (dim_asm - in_x, in_y),
      (1, false) => (in_y, dim_asm - in_x),
      (1, true) => (dim_asm - in_y, dim_asm - in_x),
      (2, false) => (dim_asm - in_x, dim_asm - in_y),
      (2, true) => (in_x, dim_asm - in_y),
      (3, false) => (dim_asm - in_y, in_x),
      (3, true) => (in_y, in_x),
      _ => {
        unreachable!("Rotation should not be outside of 0..=3");
      }
    };
    assembled[y][x]
  };

  for flip in [false, true] {
    for rot in 0..=3 {
      let mut found = 0;
      // Simlar to Tile.get(x, y), we'll start scanning transformed coordinates.
      // We look for the middle line of the serpent, as it's pretty unique,
      // then check for the single hash above and the patterned line below.
      // If we find it, add to the count and keep going.
      for pre_y in 1..(assembled.len() - 1) {
        'candidate: for pre_x in 0..(assembled[0].len() - 20) {
          // Look for the middle line, which has 20 spaces and 8 of them need to be set.
          for pre_x2 in [
            pre_x,
            pre_x + 5,
            pre_x + 6,
            pre_x + 11,
            pre_x + 12,
            pre_x + 17,
            pre_x + 18,
            pre_x + 19,
          ] {
            if !get_asm(rot, flip, pre_x2, pre_y) {
              continue 'candidate;
            }
          }
          // If we get here, the middle line matched, so check the line above
          if !get_asm(rot, flip, pre_x + 18, pre_y - 1) {
            continue 'candidate;
          }
          // And the line below
          for pre_x3 in [
            pre_x + 1,
            pre_x + 4,
            pre_x + 7,
            pre_x + 10,
            pre_x + 13,
            pre_x + 16,
          ] {
            if !get_asm(rot, flip, pre_x3, pre_y + 1) {
              continue 'candidate;
            }
          }

          // If we get here, we found a sea monster.
          found += 1;
        }
      }

      if found > 0 {
        return Ok(found);
      }
    }
  }

  bail!("Failed to find any sea monsters");
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .split(|l| l.is_empty())
        .map(|group| {
          let id: usize = group[0][5..=8].parse().unwrap();
          let mut tile = [false; 100];
          for (y, row) in group[1..].iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
              if ch == '#' {
                let i = x + (y * 10);
                tile[i] = true;
              }
            }
          }
          (id, tile)
        })
        .collect(),
    )
  }

  fn part1(&self, init_tiles: &Parsed, _: Option<String>) -> Result<P1Out> {
    let dim = (init_tiles.len() as f64).sqrt() as usize;
    let arrangement = find_arrangement(init_tiles)?;
    let nw = arrangement[0].get_id();
    let ne = arrangement[dim - 1].get_id();
    let sw = arrangement[arrangement.len() - dim].get_id();
    let se = arrangement[arrangement.len() - 1].get_id();
    Ok(nw * ne * sw * se)
  }

  fn part2(&self, init_tiles: &Parsed, _: Option<String>) -> Result<P2Out> {
    let dim = (init_tiles.len() as f64).sqrt() as usize;
    let arrangement = find_arrangement(init_tiles)?;
    let assembled = build_part2_image(dim, &arrangement);
    let all_hash_count: usize = assembled
      .iter()
      .map(|row| row.iter().filter(|b| **b).count())
      .sum();
    let num_monsters = count_monsters(assembled)?;
    // Sea monsters have 15 cells that are part of them, so we just subtract that many per monster.
    Ok(all_hash_count - (num_monsters * 15))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 20)
}
