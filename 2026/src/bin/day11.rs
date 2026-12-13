use advent_lib::runner::{Day, PartId};
use anyhow::Result;

fn range_intersection(
  (min_a, max_a): (i64, i64),
  (min_b, max_b): (i64, i64),
) -> Option<(i64, i64)> {
  let start = min_a.max(min_b);
  let end = max_a.min(max_b);
  (start <= end).then_some((start, end))
}

fn merge_adjacent_ranges(ranges: &mut [(i64, i64)]) -> Vec<(i64, i64)> {
  ranges.sort_unstable();
  let mut merged: Vec<(i64, i64)> = vec![];
  for &(min, max) in ranges.iter() {
    if let Some((_last_min, last_max)) = merged.last_mut()
      && min <= *last_max + 1
    {
      *last_max = (*last_max).max(max);
    } else {
      merged.push((min, max));
    }
  }
  merged
}

#[derive(Debug)]
struct Instruction {
  v: i64,
  is_sub: bool,
  cond: Option<(bool, i64)>,
}
impl Instruction {
  fn cond_range(&self) -> (i64, i64) {
    match self.cond {
      None => (i64::MIN, i64::MAX),
      Some((false, n)) => (i64::MIN, n - 1),
      Some((true, n)) => (n + 1, i64::MAX),
    }
  }

  fn cond_range_inverted(&self) -> Option<(i64, i64)> {
    match self.cond {
      None => None,
      Some((false, n)) => Some((n, i64::MAX)),
      Some((true, n)) => Some((i64::MIN, n)),
    }
  }

  fn op_inverted(&self, (min, max): &(i64, i64)) -> (i64, i64) {
    if self.is_sub {
      (self.v - max, self.v - min)
    } else {
      (min - self.v, max - self.v)
    }
  }

  fn invert(&self, outputs: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let cond = self.cond_range();
    let cond_inverted = self.cond_range_inverted();
    let mut inputs = vec![];
    for output in outputs.iter() {
      if let Some(input) = range_intersection(self.op_inverted(output), cond) {
        inputs.push(input);
      }
      if let Some(skipped) = cond_inverted.and_then(|range| range_intersection(*output, range)) {
        inputs.push(skipped);
      }
    }
    merge_adjacent_ranges(&mut inputs)
  }
}

type P1Out = i64;
type P2Out = i64;
type Parsed = Vec<Instruction>;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          let (_, line) = line.split_once(" = ").unwrap();
          let (raw, cond_raw) = line.split_once(" if acc ").unwrap_or((line, ""));
          let cond = if cond_raw.is_empty() {
            None
          } else {
            Some((cond_raw.starts_with(">"), cond_raw[2..].parse().unwrap()))
          };
          if raw.contains(" + ") {
            let (_, v) = raw.split_once(" + ").unwrap();
            Instruction {
              v: v.parse().unwrap(),
              is_sub: false,
              cond,
            }
          } else if raw.contains(" - ") {
            let (v, _) = raw.split_once(" - ").unwrap();
            Instruction {
              v: v.parse().unwrap(),
              is_sub: true,
              cond,
            }
          } else {
            panic!("That is not a line I expected to see, {line}");
          }
        })
        .collect(),
    )
  }

  fn part1(&self, instructions: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut acc = 2026;
    for Instruction { v, is_sub, cond } in instructions.iter() {
      if cond.is_none_or(|(is_gt, cond_v)| (!is_gt && acc < cond_v) || (is_gt && acc > cond_v)) {
        if *is_sub {
          acc = *v - acc;
        } else {
          acc += *v;
        }
      }
    }
    Ok(acc)
  }

  fn part2(&self, instructions: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(
      instructions
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |acc, inst| inst.invert(&acc))
        .iter()
        .map(|&(min, max)| max - min + 1)
        .sum(),
    )
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 11)
}
