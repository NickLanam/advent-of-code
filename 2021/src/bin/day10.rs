use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;

// Score of first illegal character (0 if n/a), then list of missing closers
type Parsed = Vec<(usize, Vec<char>)>;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          let mut first_illegal_score = 0;
          let mut expected_closers: Vec<char> = vec![];
          for ch in line.chars() {
            match ch {
              '(' => {
                expected_closers.push(')');
              }
              '[' => {
                expected_closers.push(']');
              }
              '{' => {
                expected_closers.push('}');
              }
              '<' => {
                expected_closers.push('>');
              }
              ')' => {
                if let Some(')') = expected_closers.pop() {
                  // Okay
                } else {
                  first_illegal_score = 3;
                  break;
                }
              }
              ']' => {
                if let Some(']') = expected_closers.pop() {
                  // Okay
                } else {
                  first_illegal_score = 57;
                  break;
                }
              }
              '}' => {
                if let Some('}') = expected_closers.pop() {
                  // Okay
                } else {
                  first_illegal_score = 1197;
                  break;
                }
              }
              '>' => {
                if let Some('>') = expected_closers.pop() {
                  // Okay
                } else {
                  first_illegal_score = 25137;
                  break;
                }
              }
              _ => panic!("Unexpected: {ch}"),
            }
          }
          (first_illegal_score, expected_closers)
        })
        .collect(),
    )
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(lines.iter().map(|l| l.0).sum())
  }

  fn part2(&self, lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut scores: Vec<usize> = lines
      .iter()
      .filter(|l| l.0 == 0)
      .map(|(_, next)| {
        let mut out = 0;
        for &ch in next.iter().rev() {
          out *= 5;
          out += match ch {
            ')' => 1,
            ']' => 2,
            '}' => 3,
            '>' => 4,
            _ => panic!("Stack built wrong"),
          };
        }
        out
      })
      .collect();
    scores.sort();
    Ok(scores[scores.len() / 2])
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 10)
}
