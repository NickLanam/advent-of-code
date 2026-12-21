use std::collections::VecDeque;

use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = (VecDeque<usize>, VecDeque<usize>);

fn part2_subgame(deck_1: &mut VecDeque<usize>, deck_2: &mut VecDeque<usize>, id: usize) -> usize {
  let mut seen: Vec<(Vec<usize>, Vec<usize>)> = vec![];
  while !deck_1.is_empty() && !deck_2.is_empty() {
    // First: if we've already seen this state in this sub-game, player 1 just wins.
    let for_seen = (
      deck_1.iter().cloned().collect(),
      deck_2.iter().cloned().collect(),
    );
    if seen.contains(&for_seen) {
      return 1;
    } else {
      seen.push(for_seen);
    }

    // Look at the top cards to decide whether we're running a sub-game, or using the normal rules.
    let c1 = deck_1.pop_front().unwrap();
    let c2 = deck_2.pop_front().unwrap();

    // Sub-game logic
    if c1 <= deck_1.len() && c2 <= deck_2.len() {
      let mut sub_1 = deck_1.iter().take(c1).cloned().collect();
      let mut sub_2 = deck_2.iter().take(c2).cloned().collect();
      if part2_subgame(&mut sub_1, &mut sub_2, id + 1) == 1 {
        deck_1.push_back(c1);
        deck_1.push_back(c2);
      } else {
        deck_2.push_back(c2);
        deck_2.push_back(c1);
      }
    } else {
      if c1 > c2 {
        deck_1.push_back(c1);
        deck_1.push_back(c2);
      } else if c2 > c1 {
        deck_2.push_back(c2);
        deck_2.push_back(c1);
      }
    }
  }
  if deck_1.is_empty() { 2 } else { 1 }
}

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

  fn part2(&self, init: &Parsed, _: Option<String>) -> Result<P2Out> {
    let (mut deck_1, mut deck_2) = init.clone();
    let winning_deck = if part2_subgame(&mut deck_1, &mut deck_2, 1) == 1 {
      deck_1
    } else {
      deck_2
    };
    Ok(
      winning_deck
        .iter()
        .rev()
        .enumerate()
        .map(|(i, c)| (i + 1) * *c)
        .sum(),
    )
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 22)
}
