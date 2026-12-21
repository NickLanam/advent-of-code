use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = (usize, Vec<usize>);

fn majority_bit(i: usize, data: &[usize]) -> usize {
  let sum = data.iter().fold(0, |acc, c| {
    acc
      + (if (c & 2_usize.pow(i as u32)) > 0 {
        1
      } else {
        0
      })
  });
  if sum * 2 >= data.len() { 1 } else { 0 }
}

fn get_signal(width: usize, data: &[usize], want_0: bool) -> usize {
  let mut kept: Vec<usize> = data.iter().cloned().collect();
  let mut i = width;
  while kept.len() > 1 && i > 0 {
    i -= 1;
    let k = majority_bit(i, &kept) == 1;
    kept.retain(|&n| {
      if want_0 == ((n & (2_usize.pow(i as u32))) == 0) {
        !k
      } else {
        k
      }
    });
  }
  kept[0]
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok((
      lines[0].len(),
      lines
        .iter()
        .map(|n| usize::from_str_radix(n, 2).unwrap())
        .collect(),
    ))
  }

  fn part1(&self, (width, data): &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut gamma = 0;
    let mut epsilon = 0;
    for i in 0..*width {
      let m = majority_bit(i, data);
      gamma += m << i;
      epsilon += (1 - m) << i;
    }
    Ok(gamma * epsilon)
  }

  fn part2(&self, (width, data): &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(get_signal(*width, data, true) * get_signal(*width, data, false))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 3)
}
