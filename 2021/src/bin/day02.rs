use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = i32;
type P2Out = i32;
type Parsed = Vec<(i32, i32)>;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          let (dir, n_raw) = line.split_once(" ").unwrap();
          let n: i32 = n_raw.parse().unwrap();
          match dir {
            "down" => (0, n),
            "up" => (0, -n),
            "forward" => (n, 0),
            _ => panic!("Incorrect inputs"),
          }
        })
        .collect(),
    )
  }

  fn part1(&self, steps: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut x = 0;
    let mut y = 0;
    for &(dx, dy) in steps.iter() {
      x += dx;
      y += dy;
    }
    Ok(x * y)
  }

  fn part2(&self, steps: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut x = 0;
    let mut y = 0;
    let mut d = 0;
    for &(dx, dy) in steps.iter() {
      d += y * dx;
      x += dx;
      y += dy;
    }
    Ok(x * d)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 2)
}
