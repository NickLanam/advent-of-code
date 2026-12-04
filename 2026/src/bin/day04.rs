use advent_lib::runner::{Day, PartId};
use anyhow::{Result, bail};

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<Vec<char>>;

fn solve_one(line: &Vec<char>) -> Result<usize> {
  let known: Vec<(usize, u8)> = line
    .iter()
    .enumerate()
    .filter(|(_, ch)| **ch != '?')
    .map(|(i, ch)| (i, *ch as u8))
    .collect();

  let mut frequencies = vec![0; line.len()];

  'sizes: for size in 1..=line.len() {
    frequencies[..size].fill(0);
    for &(i, ch) in known.iter() {
      match frequencies[i % size] {
        0 => frequencies[i % size] = ch,
        bad if bad != ch => continue 'sizes,
        _ => {}
      }
    }
    return Ok(size);
  }

  bail!("Failed to find a solution for {line:?}");
}

fn solve(lines: &Vec<Vec<char>>) -> Result<usize> {
  let mut sum = 0;

  for line in lines {
    sum += solve_one(line)?;
  }

  Ok(sum)
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines.iter().map(|l| l.chars().collect()).collect())
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    solve(lines)
  }

  fn part2(&self, lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    let big_line = lines.concat();
    solve(&vec![big_line])
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 4)
}
