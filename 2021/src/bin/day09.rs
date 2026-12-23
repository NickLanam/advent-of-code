use advent_lib::{
  grid::{Infinite2dGrid, Infinite2dSet},
  runner::{Day, PartId},
};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Infinite2dGrid<usize>;

fn flood_fill(grid: &Infinite2dGrid<usize>, sx: i32, sy: i32) -> Infinite2dSet {
  let mut seen = Infinite2dSet::new(grid.len());
  seen.insert(sx, sy);
  let mut frontier: Vec<(i32, i32)> = vec![(sx, sy)];
  while let Some((x, y)) = frontier.pop() {
    for (nx, ny) in [(x - 1, y), (x, y - 1), (x + 1, y), (x, y + 1)] {
      if !seen.contains(nx, ny)
        && let Some(&v) = grid.get(nx, ny)
        && v < 9
      {
        seen.insert(nx, ny);
        frontier.push((nx, ny));
      }
    }
  }
  seen
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(Infinite2dGrid::from_input_lines(&lines, |ch| {
      ch.to_digit(10).unwrap() as usize
    }))
  }

  fn part1(&self, grid: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(
      grid
        .entries()
        .map(|(x, y, &v)| {
          if v < 9
            && [(x - 1, y), (x, y - 1), (x + 1, y), (x, y + 1)]
              .iter()
              .all(|&(x2, y2)| grid.get(x2, y2).copied().unwrap_or(usize::MAX) > v)
          {
            v + 1
          } else {
            0
          }
        })
        .sum(),
    )
  }

  fn part2(&self, grid: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut basins: Vec<Infinite2dSet> = vec![];
    for (x, y, &v) in grid.entries() {
      if v >= 9 || basins.iter().any(|b| b.contains(x, y)) {
        continue;
      }
      basins.push(flood_fill(grid, x, y));
    }
    basins.sort_by_key(|b| std::cmp::Reverse(b.len()));
    assert!(basins.len() >= 3, "There are not enough basins to solve");
    Ok(basins[0].len() * basins[1].len() * basins[2].len())
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 9)
}
