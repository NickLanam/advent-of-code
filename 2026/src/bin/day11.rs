use advent_lib::runner::{Day, PartId};
use anyhow::Result;

#[derive(Debug)]
struct Instruction {
  v: i64,
  is_sub: bool,
  cond: Option<(bool, i64)>,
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

  fn part2(&self, _lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 11)
}
