use advent_lib::{
  grid::Infinite2dGrid,
  runner::{Day, PartId},
};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<(i32, i32, i32, i32)>;

fn solve(lines: &[(i32, i32, i32, i32)], with_diagonals: bool) -> usize {
  let mut grid = Infinite2dGrid::<usize>::new(lines.len());

  for &(x1, y1, x2, y2) in lines {
    if x1 != x2 && y1 != y2 && !with_diagonals {
      continue;
    }
    let mut x = x1;
    let mut y = y1;
    let dx = if x1 < x2 { 1 } else { -1 };
    let dy = if y1 < y2 { 1 } else { -1 };
    *grid.entry(x, y).or_insert(0) += 1;
    while x != x2 || y != y2 {
      if x != x2 {
        x += dx;
      }
      if y != y2 {
        y += dy;
      }
      *grid.entry(x, y).or_insert(0) += 1;
    }
  }

  grid.values().filter(|&&n| n > 1).count()
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          let (l, r) = line.split_once(" -> ").unwrap();
          let (x1, y1) = l.split_once(',').unwrap();
          let (x2, y2) = r.split_once(',').unwrap();
          (
            x1.parse().unwrap(),
            y1.parse().unwrap(),
            x2.parse().unwrap(),
            y2.parse().unwrap(),
          )
        })
        .collect(),
    )
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(lines, false))
  }

  fn part2(&self, lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(lines, true))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 5)
}
