use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<usize>;

fn solve(measures: &[usize], window_size: usize) -> usize {
  let mut out = 0;
  let mut prev = usize::MAX;
  for i in 0..=(measures.len() - window_size) {
    let next = measures[i..(i + window_size)].iter().sum();
    if next > prev {
      out += 1;
    }
    prev = next;
  }
  out
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines.iter().map(|n| n.parse().unwrap()).collect())
  }

  fn part1(&self, measures: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(measures, 1))
  }

  fn part2(&self, measures: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(measures, 3))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 1)
}
