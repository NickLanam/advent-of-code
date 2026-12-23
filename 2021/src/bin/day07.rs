use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<usize>;

fn solve(data: &[usize], transform: impl Fn(usize) -> usize) -> usize {
  let len = *data.last().unwrap();
  (0..len)
    .map(|i| {
      data
        .iter()
        .fold(0, |acc, &c| acc + transform(c.abs_diff(i)))
    })
    .min()
    .unwrap()
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines[0].split(',').map(|n| n.parse().unwrap()).collect())
  }

  fn part1(&self, data: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(data, |x| x))
  }

  fn part2(&self, data: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(data, |x| (x * (x + 1)) / 2))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 7)
}
