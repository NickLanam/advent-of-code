use advent_lib::{
  grid::Infinite2dGrid,
  runner::{Day, PartId},
};
use anyhow::Result;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
  Wall,
  Damaged,
  NS,
  EW,
  SE,
  SW,
  NE,
  NW,
}
impl From<char> for Tile {
  fn from(value: char) -> Self {
    match value {
      '#' => Self::Wall,
      '.' => Self::Damaged,
      '|' => Self::NS,
      '-' => Self::EW,
      'F' => Self::SE,
      '7' => Self::SW,
      'L' => Self::NE,
      'J' => Self::NW,
      _ => panic!("Unrecognized input character: {value}"),
    }
  }
}
impl std::fmt::Display for Tile {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(
      f,
      "{}",
      match self {
        Self::Wall => '#',
        Self::Damaged => '.',
        Self::NS => '|',
        Self::EW => '-',
        Self::SE => 'F',
        Self::SW => '7',
        Self::NE => 'L',
        Self::NW => 'J',
      }
    )
  }
}
impl Tile {
  fn blocks_from_north(&self) -> bool {
    matches!(self, Tile::Wall | Tile::SE | Tile::EW | Tile::SW)
  }
  fn blocks_from_east(&self) -> bool {
    matches!(self, Tile::Wall | Tile::NS | Tile::NW | Tile::SW)
  }
  fn blocks_from_south(&self) -> bool {
    matches!(self, Tile::Wall | Tile::NE | Tile::EW | Tile::NW)
  }
  fn blocks_from_west(&self) -> bool {
    matches!(self, Tile::Wall | Tile::NS | Tile::NE | Tile::SE)
  }
}

type P1Out = usize;
type P2Out = usize;
type Parsed = (usize, usize, Infinite2dGrid<Tile>);

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok((
      lines[0].len(),
      lines.len(),
      Infinite2dGrid::from_input_lines(&lines, Tile::from),
    ))
  }

  fn part1(&self, (w, h, init_grid): &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut grid = init_grid.clone();

    // First, try to transform any unsolved items into solved ones if they could only possibly be one two-connection item.
    // Do this repeatedly until we find no transformations.
    'fill: loop {
      println!("=== Step ===");
      for y in 0..(*h as i32) {
        for x in 0..(*w as i32) {
          let t = grid.get(x, y).unwrap();
          print!("{t}");
        }
        println!();
      }
      println!();

      for y in 0..(*h as i32) {
        for x in 0..(*w as i32) {
          if grid.get(x, y).is_some_and(|t| *t == Tile::Damaged) {
            let n_blocked = grid.get(x, y - 1).is_none_or(|t| t.blocks_from_south());
            let e_blocked = grid.get(x + 1, y).is_none_or(|t| t.blocks_from_west());
            let s_blocked = grid.get(x, y + 1).is_none_or(|t| t.blocks_from_north());
            let w_blocked = grid.get(x - 1, y).is_none_or(|t| t.blocks_from_east());

            // TODO: 1,0 in the sample is not blocked from THREE directions, but it HAS strong connection
            // from just two of those three. Need to separate the logic, as elegant as it would have been.

            grid.insert(
              x,
              y,
              match (n_blocked, e_blocked, s_blocked, w_blocked) {
                (true, true, false, false) => Tile::SW,
                (true, false, true, false) => Tile::EW,
                (true, false, false, true) => Tile::SE,
                (false, true, true, false) => Tile::NW,
                (false, true, false, true) => Tile::NS,
                (false, false, true, true) => Tile::NE,
                _ => continue,
              },
            );
            continue 'fill;
          }
        }
      }
      // If we get here, we didn't change anything in the loop
      break;
    }

    // Now calculate the score.
    let mut score = 0;
    println!("I computed this outcome:");
    for y in 0..(*h as i32) {
      for x in 0..(*w as i32) {
        let t = grid.get(x, y).unwrap();
        print!("{t}");
        let pf = 1 + (1_000 * (x as usize)) + (y as usize);
        score += pf
          * match t {
            Tile::NS => 2,
            Tile::EW => 3,
            Tile::SE => 5,
            Tile::SW => 7,
            Tile::NE => 11,
            Tile::NW => 13,
            _ => 0,
          };
      }
      println!();
    }

    println!("{w}x{h}");
    Ok(score)
  }

  fn part2(&self, _lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 9)
}
