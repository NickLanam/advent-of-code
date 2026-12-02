use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<char>;

const SEQ: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines[0].chars().collect())
  }

  fn part1(&self, chars: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut i = 0;
    for &ch in chars {
      let p = i % 6;
      let n = SEQ.iter().position(|&c| c == ch).unwrap();
      if n < p {
        i += 6 - (p - n);
      } else if n == p {
        i += 6;
      } else if n > p {
        i += n - p;
      }
    }
    Ok(i)
  }

  fn part2(&self, init: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut rem = init.clone();
    let mut i = 0;
    while !rem.is_empty() {
      let (take_index, _) = rem
        .iter()
        .enumerate()
        .max_by_key(|(_, ch)| {
          let p = i % 6;
          let n = SEQ.iter().position(|&c| c == **ch).unwrap();
          if n < p {
            i + (6 - (p - n))
          } else if n == p {
            i + 6
          } else if n > p {
            i + n - p
          } else {
            unreachable!()
          }
        })
        .unwrap();
      // Okay, now actually take that one and then do the part1 thing from there
      let taken = rem.remove(take_index);
      let p = i % 6;
      let n = SEQ.iter().position(|&c| c == taken).unwrap();
      if n < p {
        i += 6 - (p - n);
      } else if n == p {
        i += 6;
      } else if n > p {
        i += n - p;
      }
    }
    Ok(i)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 2)
}
