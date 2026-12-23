use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<usize>;

fn solve(init: &[usize], limit: usize) -> usize {
  let mut buckets: [usize; 9] = [0; 9];
  for &f in init.iter() {
    buckets[f] += 1;
  }
  for _ in 0..limit {
    buckets = [
      buckets[1],
      buckets[2],
      buckets[3],
      buckets[4],
      buckets[5],
      buckets[6],
      buckets[7] + buckets[0],
      buckets[8],
      buckets[0],
    ];
  }
  buckets.iter().sum()
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines[0].split(',').map(|n| n.parse().unwrap()).collect())
  }

  fn part1(&self, fish: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(fish, 80))
  }

  fn part2(&self, fish: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(fish, 256))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 6)
}
