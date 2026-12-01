use std::collections::HashMap;

use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<usize>;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines.iter().map(|n| n.parse().unwrap()).collect())
  }

  fn part1(&self, ints: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut map: HashMap<usize, usize> = HashMap::with_capacity(ints.len());
    for &int in ints.iter() {
      let entry = map.entry(int).or_insert(0);
      *entry += 1;
    }
    let mut freq: Vec<(&usize, &usize)> = map.iter().collect();
    freq.sort_by(|(_, a), (_, b)| a.cmp(b).reverse());
    Ok(freq[0].0 * freq[1].0 * freq[2].0)
  }

  fn part2(&self, ints: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut map: HashMap<usize, usize> = HashMap::with_capacity(ints.len());
    for &int in ints.iter() {
      let entry = map.entry(int).or_insert(0);
      *entry += 1;
    }
    let mut freq: Vec<(&usize, &usize)> = map.iter().collect();
    freq.sort_by_key(|(_, a)| *a);
    Ok(freq[0].0 * freq[1].0 * freq[2].0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 1)
}
