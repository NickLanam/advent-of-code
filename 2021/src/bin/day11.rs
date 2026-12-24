use advent_lib::{
  grid::{Infinite2dGrid, Infinite2dSet},
  runner::{Day, PartId},
};
use anyhow::{Result, bail};

type P1Out = usize;
type P2Out = usize;
type Parsed = Infinite2dGrid<usize>;

fn step(grid: &mut Infinite2dGrid<usize>) -> usize {
  let mut flashed = Infinite2dSet::new(grid.len());

  // First, increment the entire grid by one
  let mut next: Infinite2dGrid<usize> = grid.entries().map(|(x, y, v)| ((x, y), *v + 1)).collect();

  // Now, flash energized cells that haven't flashed this step yet, repeating until none do so.
  loop {
    let mut to_flash = Infinite2dSet::new(grid.len());
    for (x, y, &v) in next.entries() {
      if v > 9 && !flashed.contains(x, y) {
        to_flash.insert(x, y);
        flashed.insert(x, y);
      }
    }

    if to_flash.is_empty() {
      break;
    } else {
      // Increment all eight neighbor nodes
      for (x, y) in to_flash.keys() {
        for (nx, ny) in [
          (x - 1, y - 1),
          (x, y - 1),
          (x + 1, y - 1),
          (x - 1, y),
          (x + 1, y),
          (x - 1, y + 1),
          (x, y + 1),
          (x + 1, y + 1),
        ] {
          next.entry(nx, ny).and_modify(|v| {
            *v += 1;
          });
        }
      }
    }
  }

  // Before finishing the step, set all nodes that did flash to 0.
  for (x, y) in flashed.keys() {
    next.insert(x, y, 0);
  }

  std::mem::swap(grid, &mut next);
  flashed.len()
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(Infinite2dGrid::from_input_lines(&lines, |ch| {
      ch.to_digit(10).unwrap() as usize
    }))
  }

  fn part1(&self, init_grid: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut grid = init_grid.clone();
    Ok((0..100).map(|_| step(&mut grid)).sum())
  }

  fn part2(&self, init_grid: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut grid = init_grid.clone();

    for i in 1..=1_000 {
      let flashed = step(&mut grid);
      if flashed == grid.len() {
        return Ok(i);
      }
    }

    bail!("Failed to find in 100k steps");
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 11)
}
