use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = String;
type P2Out = String;
type Parsed = (Vec<char>, usize, usize);

/// Pretty straightforward triangular number shenanigans.
/// A welcome reprieve from yesterday's linear algebra problem.
fn solve(seed: Vec<char>, start: usize, length: usize) -> String {
  let from = start - 1;
  let to = from + length;
  (from..to)
    .map(|p| {
      let l = seed.len();
      let mut i = p;
      while i >= l {
        i -= l;
        let n = (1 + 8 * i).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;
        i = 2 * (n - 1) - (i - sum);
      }
      seed[i]
    })
    .collect()
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let (_, seed) = lines[0].split_once(": ").unwrap();
    let (_, start) = lines[1].split_once(": ").unwrap();
    let (_, length) = lines[2].split_once(": ").unwrap();
    Ok((
      seed.chars().collect(),
      start.parse().unwrap(),
      length.parse().unwrap(),
    ))
  }

  fn part1(&self, (seed, start, length): &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(seed.clone(), *start, *length))
  }

  fn part2(&self, (seed, start, length): &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(seed.clone(), *start + 100_000_000_000_000, *length))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 8)
}
