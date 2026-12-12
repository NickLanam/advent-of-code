use std::collections::VecDeque;

use advent_lib::{
  grid::Infinite2dSet,
  runner::{Day, PartId},
};
use anyhow::Result;

struct Maze {
  starts: Vec<(i32, i32)>,
  goals: Vec<(i32, i32)>,
  grid: Infinite2dSet,
}

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<Maze>;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .split(|l| l.is_empty())
        .map(|maze_lines| {
          let h = maze_lines.len();
          let w = maze_lines[0].len();
          let mut grid = Infinite2dSet::new(w * h);
          let mut starts = vec![];
          let mut goals = vec![];
          for (y, row) in maze_lines.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
              match ch {
                '.' => {
                  grid.insert(x as i32, y as i32);
                }
                'S' => {
                  grid.insert(x as i32, y as i32);
                  starts.push((x as i32, y as i32));
                }
                '@' => {
                  grid.insert(x as i32, y as i32);
                  goals.push((x as i32, y as i32));
                }
                '#' => {}
                _ => {
                  panic!("This does not look like real input");
                }
              }
            }
          }
          Maze {
            starts,
            goals,
            // w: w as i32,
            // h: h as i32,
            grid,
          }
        })
        .collect(),
    )
  }

  fn part1(&self, mazes: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(
      mazes
        .iter()
        .map(|maze| {
          let mut sum = 0;

          for &(start_x, start_y) in maze.starts.iter() {
            // Straightforward BFS. Count the length of the first path we find to any goal.
            let mut frontier: VecDeque<(i32, i32, usize)> = VecDeque::from([(start_x, start_y, 0)]);
            let mut seen = Infinite2dSet::new(maze.grid.len());
            seen.insert(start_x, start_y);
            while let Some((x, y, cost)) = frontier.pop_front() {
              if maze.goals.contains(&(x, y)) {
                sum += cost;
                break;
              }
              for (nx, ny) in [(x, y - 1), (x - 1, y), (x, y + 1), (x + 1, y)] {
                if maze.grid.contains(nx, ny) && !seen.contains(nx, ny) {
                  seen.insert(nx, ny);
                  frontier.push_back((nx, ny, cost + 1));
                }
              }
            }
          }

          sum
        })
        .product(),
    )
  }

  fn part2(&self, _mazes: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 10)
}
