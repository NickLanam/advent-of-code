use std::collections::VecDeque;

use advent_lib::runner::{Day, PartId};
use anyhow::{Result, bail};

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<Vec<char>>;

fn fully_valid_p1(line: &Vec<char>, test: &Vec<char>) -> Result<bool> {
  if test.is_empty() {
    return Ok(false);
  }
  if line.len() < test.len() {
    bail!("Line {line:?} is shorter than its test, {test:?}");
  }
  let mut times = 0;
  while test.len() * times < line.len() {
    // println!("times={times}, line={line:?}, test={test:?}");
    for (i, t_ch) in test.iter().enumerate() {
      if (test.len() * times) + i >= line.len() {
        break;
      }
      let l_ch = line[(test.len() * times) + i];
      if !(l_ch == '?' || l_ch == *t_ch) {
        return Ok(false);
      }
    }
    times += 1;
  }
  Ok(true)
}

/// Tests that the, uh, test, when only repeated once, matches that far.
/// Does not check if repeating the instructions gets to the entire line or not,
/// use fully_valid_p1 for that. We need to identify the two cases separately
/// in order to know what paths are valid for exploration.
fn does_not_conflict_p1(line: &Vec<char>, test: &Vec<char>) -> Result<bool> {
  if test.is_empty() {
    return Ok(true);
  }
  if line.len() < test.len() {
    bail!("Line {line:?} is shorter than its test, {test:?}");
  }
  for (i, t_ch) in test.iter().enumerate() {
    if !(line[i] == '?' || line[i] == *t_ch) {
      return Ok(false);
    }
  }
  Ok(true)
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines.iter().map(|l| l.chars().collect()).collect())
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut sum = 0;
    'line: for line in lines {
      // Brute force: we try every valid sequence from length 1 up until something works,
      // and add that length to the sum when we find it.
      let mut frontier: VecDeque<Vec<char>> = VecDeque::from(vec![vec![]]);
      while let Some(test) = frontier.pop_front() {
        if frontier.len() > 10_000 {
          bail!(
            "Frontier reached 10k entries, giving up because this solution is clearly not pruning well enough"
          );
        }
        if test.len() > line.len() {
          bail!("Test {test:?} got longer than line, {line:?}");
        }
        if fully_valid_p1(line, &test)? {
          println!("We match line {line:?} with sequence {test:?}");
          sum += test.len();
          continue 'line;
        } else if does_not_conflict_p1(line, &test)? {
          let next_line_char = line[test.len()];
          if next_line_char != '?' {
            let mut next = test.clone();
            next.push(next_line_char);
            frontier.push_back(next);
          } else {
            for nc in ['r', 'o', 'y', 'g', 'b', 'v'] {
              let mut next = test.clone();
              next.push(nc);
              frontier.push_back(next);
            }
          }
        }
        // Otherwise, it DOES conflict, or we exceeded the test length, and this path is bunk
      }
    }
    Ok(sum)
  }

  fn part2(&self, lines: &Parsed, sample_name: Option<String>) -> Result<P2Out> {
    let big_line = lines.concat();
    // TODO: Comically slow. I dared to hope I would not need to optimize something that only takes 20ms for part 1.
    // But it's a brute force solution, so what did I expect?
    self.part1(&vec![big_line], sample_name)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 4)
}
