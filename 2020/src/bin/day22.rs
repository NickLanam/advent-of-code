use std::collections::VecDeque;

use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = (VecDeque<usize>, VecDeque<usize>);

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let mut decks: Vec<Vec<usize>> = lines
      .splitn(2, |l| l.is_empty())
      .map(|deck| {
        deck[1..]
          .iter()
          .map(|n| n.parse::<usize>().unwrap())
          .collect()
      })
      .collect();
    assert!(decks.len() == 2, "That is not two decks");
    let deck_2 = VecDeque::from(decks.pop().unwrap());
    let deck_1 = VecDeque::from(decks.pop().unwrap());
    Ok((deck_1, deck_2))
  }

  fn part1(&self, init: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut deck_1 = init.0.clone();
    let mut deck_2 = init.1.clone();
    while !deck_1.is_empty() && !deck_2.is_empty() {
      let c1 = deck_1.pop_front().unwrap();
      let c2 = deck_2.pop_front().unwrap();
      if c1 > c2 {
        deck_1.push_back(c1);
        deck_1.push_back(c2);
      } else if c2 > c1 {
        deck_2.push_back(c2);
        deck_2.push_back(c1);
      }
    }
    let winning_deck = if deck_1.is_empty() { deck_2 } else { deck_1 };
    Ok(
      winning_deck
        .iter()
        .rev()
        .enumerate()
        .map(|(i, c)| (i + 1) * *c)
        .sum(),
    )
  }

  fn part2(&self, _lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 22)
}
