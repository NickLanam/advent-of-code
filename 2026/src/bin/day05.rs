use advent_lib::runner::{Day, PartId};
use anyhow::Result;
use fnv::{FnvBuildHasher, FnvHashSet};

#[derive(Clone, Copy, Debug)]
enum Op {
  Append(usize),
  Mul(usize),
  Div(usize),
  Rep(usize, usize),
  Oct,
  Bksp,
}

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<Op>;

fn apply_button(n: usize, button: &Op) -> usize {
  match button {
    Op::Append(v) => (n * 10) + *v,
    Op::Mul(v) => n * (*v),
    Op::Div(v) => n / (*v),
    Op::Oct => format!("{n:o}").parse().unwrap(),
    Op::Bksp => n / 10,
    Op::Rep(a, b) => format!("{n}")
      .replace(&a.to_string(), &b.to_string())
      .parse()
      .unwrap(),
  }
}

fn solve(buttons: &Parsed, max_presses: usize) -> Result<usize> {
  // At each length, we store solutions we already know about to pre-populate the frontier
  // at the next length (weak memoization, but it works).
  let mut memo: Vec<FnvHashSet<usize>> = vec![FnvHashSet::with_capacity_and_hasher(
    1,
    FnvBuildHasher::default(),
  )];
  memo[0].insert(0); // Pushing no buttons gives us '   0', though that won't affect the sum.

  // This one stores whether we've found a given number at all, so we know when to add to sum.
  // We could use another hash set for this but it's marginally faster to keep track in the hot path.
  let mut found = [false; 10_000];
  let mut sum = 0;

  for len in 1..=max_presses {
    let mut added_any = false;
    let mut next_memo =
      FnvHashSet::with_capacity_and_hasher(memo[len - 1].len() * 9, FnvBuildHasher::default());
    for &from_memo in memo[len - 1].iter() {
      for button in buttons.iter() {
        let next_n = apply_button(from_memo, button);
        if next_n < 10_000 {
          next_memo.insert(next_n);
          if !found[next_n] {
            added_any = true;
            found[next_n] = true;
            sum += next_n;
          }
        }
      }
    }
    if !added_any {
      break;
    }
    memo.push(next_memo);
  }

  Ok(sum)
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines[0]
        .split(' ')
        .map(|chunk| {
          let inner = chunk[1..(chunk.len() - 1)].to_string(); // Strips the wrapping []
          if inner.contains('>') {
            let (l, r) = inner.split_once("->").unwrap();
            Op::Rep(l.parse().unwrap(), r.parse().unwrap())
          } else if let Some(v) = inner.strip_prefix('*') {
            Op::Mul(v.parse().unwrap())
          } else if let Some(v) = inner.strip_prefix('/') {
            Op::Div(v.parse().unwrap())
          } else if inner == "oct" {
            Op::Oct
          } else if inner == "bksp" {
            Op::Bksp
          } else {
            Op::Append(inner.parse().unwrap())
          }
        })
        .collect(),
    )
  }

  fn part1(&self, buttons: &Parsed, _: Option<String>) -> Result<P1Out> {
    solve(buttons, 3)
  }

  fn part2(&self, buttons: &Parsed, _: Option<String>) -> Result<P2Out> {
    solve(buttons, 100)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 5)
}
