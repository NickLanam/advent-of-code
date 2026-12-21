use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = (usize, Vec<usize>);

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    // First, just get the cards from the input.
    let sequence: Vec<usize> = lines[0]
      .chars()
      .map(|n| n.to_digit(10).unwrap() as usize)
      .collect();

    // indexed[card_face_value] = successor_face_value.
    // That is: storing the cards in face-value order, and references
    // to which card follows them in the current deck arrangement.
    // This turns out to be much easier to deal with than a linked list.
    // Sentinel value at index 0 makes the math easier.
    let mut indexed = vec![0; sequence.len() + 1];
    for (i, &n) in sequence.iter().enumerate() {
      indexed[n] = sequence[(i + 1) % sequence.len()]
    }
    Ok((sequence[0], indexed))
  }

  fn part1(&self, input: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut deck: Vec<usize> = input.1.clone();
    let mut current = input.0;
    for _ in 1..=100 {
      let mut value = current;
      let n1 = deck[current];
      let n2 = deck[n1];
      let n3 = deck[n2];
      loop {
        value -= 1;
        if value == 0 {
          value = 9;
        }
        if !(n1 == value || n2 == value || n3 == value) {
          break;
        }
      }

      deck[current] = deck[n3];
      deck[n3] = deck[value];
      deck[value] = n1;
      current = deck[current];
    }

    current = deck[1];
    let mut out = 0;
    for _ in 0..8 {
      out = (out * 10) + current;
      current = deck[current];
    }
    Ok(out)
  }

  fn part2(&self, input: &Parsed, _: Option<String>) -> Result<P2Out> {
    // Set up the deck like before, but with all the new cards in it.
    // We also have to adjust the loop size.
    let mut deck = vec![0; 1_000_001];
    for (i, &successor) in input.1.iter().enumerate() {
      deck[i] = if successor == input.0 { 10 } else { successor };
    }
    deck[1_000_000] = input.0;
    for i in 10..1_000_000 {
      deck[i] = i + 1;
    }

    // Now we just do part 1 again, with more rounds.
    let mut current = input.0;
    for _ in 1..=10_000_000 {
      let mut value = current;
      let n1 = deck[current];
      let n2 = deck[n1];
      let n3 = deck[n2];
      loop {
        value -= 1;
        if value == 0 {
          value = 1_000_000;
        }
        if !(n1 == value || n2 == value || n3 == value) {
          break;
        }
      }

      deck[current] = deck[n3];
      deck[n3] = deck[value];
      deck[value] = n1;
      current = deck[current];
    }

    // Different output from part 1.
    Ok(deck[1] * deck[deck[1]])
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 23)
}
