use advent_lib::{
  grid::Infinite2dSet,
  runner::{Day, PartId},
};
use anyhow::Result;

type P1Out = usize;
type P2Out = String;
type Parsed = (Infinite2dSet, Vec<(bool, i32)>);

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let mut splits = lines.splitn(2, |l| l.is_empty());
    let grid: Infinite2dSet = splits
      .next()
      .unwrap()
      .iter()
      .map(|line| {
        let (l, r) = line.split_once(',').unwrap();
        (l.parse().unwrap(), r.parse().unwrap())
      })
      .collect();
    let folds = splits
      .next()
      .unwrap()
      .iter()
      .map(|line| {
        let (l, r) = line.split_once('=').unwrap();
        (l.ends_with('y'), r.parse().unwrap())
      })
      .collect();
    Ok((grid, folds))
  }

  fn part1(&self, (init_grid, folds): &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut max_x;
    let mut max_y;
    let mut grid = init_grid.clone();
    for &(is_y, fold_index) in folds.iter().take(1) {
      let originals: Vec<(i32, i32)> = grid.keys().collect();
      if is_y {
        max_y = fold_index * 2;
        for (x, y) in originals {
          if y > fold_index {
            grid.remove(x, y);
            grid.insert(x, max_y - y);
          }
        }
        // max_y = fold_index;
      } else {
        max_x = fold_index * 2;
        for (x, y) in originals {
          if x > fold_index {
            grid.remove(x, y);
            grid.insert(max_x - x, y);
          }
        }
        // max_x = fold_index;
      }
    }
    Ok(grid.len())
  }

  fn part2(&self, (init_grid, folds): &Parsed, _sample_name: Option<String>) -> Result<P2Out> {
    let mut max_x = i32::MAX;
    let mut max_y = i32::MAX;
    let mut grid = init_grid.clone();
    for &(is_y, fold_index) in folds.iter() {
      let originals: Vec<(i32, i32)> = grid.keys().collect();
      if is_y {
        max_y = fold_index * 2;
        for (x, y) in originals {
          if y > fold_index {
            grid.remove(x, y);
            grid.insert(x, max_y - y);
          }
        }
        max_y = fold_index;
      } else {
        max_x = fold_index * 2;
        for (x, y) in originals {
          if x > fold_index {
            grid.remove(x, y);
            grid.insert(max_x - x, y);
          }
        }
        max_x = fold_index;
      }
    }

    let mut s = String::new();
    for y in 0..=(max_y - 1) {
      for x in 0..max_x {
        s.push_str(if grid.contains(x, y) { "#" } else { "." });
      }
      s.push_str("\n");
    }
    Ok(s.trim().to_string())
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 13)
}
