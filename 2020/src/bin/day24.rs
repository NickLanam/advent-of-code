use advent_lib::{
  grid::Infinite2dSet,
  runner::{Day, PartId},
};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Infinite2dSet;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    // A 2d plane of hexagons uses axial coordinates, called q and r.
    // With our hexes being oriented with the pointy bits north/south,
    // q moves (-west, +east); r moves (-northwest, +southeast).
    // Doing a northeast move is the same as going east, then northwest.
    // We'll follow the paths to set the initial tiles (what part 1 needs),
    // and then part 2 can simulate the variant of CGOL from there.
    let mut initial_state = Infinite2dSet::new(lines.len());
    for line in lines {
      let mut q = 0;
      let mut r = 0;
      let mut iter = line.chars();
      while let Some(ch) = iter.next() {
        let (dq, dr) = match ch {
          'e' => (1, 0),
          'w' => (-1, 0),
          'n' => match iter.next() {
            Some('e') => (1, -1),
            Some('w') => (0, -1),
            _ => panic!("Bad path"),
          },
          's' => match iter.next() {
            Some('e') => (0, 1),
            Some('w') => (-1, 1),
            _ => panic!("Bad path"),
          },
          _ => panic!("Bad path"),
        };
        q += dq;
        r += dr;
      }
      initial_state.toggle(q, r);
    }
    Ok(initial_state)
  }

  fn part1(&self, init: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(init.len())
  }

  fn part2(&self, init: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut state = init.clone();
    for _round in 1..=100 {
      let mut next = state.clone();
      // Each black tile with 0 or >2 black neighbors flips,
      // and each white tile with exactly 2 black neighbors flips.
      // We'll look at each black tile AND its neighbors to find
      // white tiles that could possibly flip.
      for (q0, r0) in state.keys() {
        // [tile, west, northwest, northeast, east, southeast, southwest]
        for (q, r) in [
          (q0, r0),
          (q0 - 1, r0),
          (q0, r0 - 1),
          (q0 + 1, r0 - 1),
          (q0 + 1, r0),
          (q0, r0 + 1),
          (q0 - 1, r0 + 1),
        ] {
          // Counting black-side neighbors of this tile
          let mut black_neighbors = 0;
          for (nq, nr) in [
            (q - 1, r),
            (q, r - 1),
            (q + 1, r - 1),
            (q + 1, r),
            (q, r + 1),
            (q - 1, r + 1),
          ] {
            if state.contains(nq, nr) {
              black_neighbors += 1;
            }
          }

          // Now for the actual rules.
          if state.contains(q, r) {
            // Black tile: flips if it has 0, 3, 4, 5, or 6 black neighbors.
            if black_neighbors == 0 || black_neighbors > 2 {
              next.remove(q, r);
            }
          } else {
            // White tile: flips if it has exactly 2 black neighbors.
            if black_neighbors == 2 {
              next.insert(q, r);
            }
          }
        }
      }
      state = next;
    }
    Ok(state.len())
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 24)
}
