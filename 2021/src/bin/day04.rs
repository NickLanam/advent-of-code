use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;

struct Parsed {
  calls: Vec<usize>,
  boards: Vec<Vec<usize>>,
}

fn play(Parsed { calls, boards }: &Parsed, stop_on_first_winner: bool) -> usize {
  let mut latest_score = 0;
  let mut done_indices: Vec<usize> = vec![];
  'calling: for i in 5..calls.len() {
    'boards: for (j, b) in boards.iter().enumerate() {
      let has_bingo: bool = (0..5).any(|x| (0..5).all(|y| calls[0..=i].contains(&b[x + (y * 5)])))
        || (0..5).any(|y| (0..5).all(|x| calls[0..=i].contains(&b[x + (y * 5)])));
      if has_bingo && !done_indices.contains(&j) {
        done_indices.push(j);
        latest_score = calls[i]
          * b
            .iter()
            .filter(|c| !calls[0..=i].contains(c))
            .copied()
            .sum::<usize>();
        if stop_on_first_winner {
          break 'calling;
        } else {
          continue 'boards;
        }
      }
    }
  }
  latest_score
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let calls: Vec<usize> = lines[0].split(',').map(|n| n.parse().unwrap()).collect();
    let mut boards: Vec<Vec<usize>> = vec![];
    for i in (2..=(lines.len() - 5)).step_by(6) {
      let mut board: Vec<usize> = vec![];
      for line in lines[i..(i + 5)].iter() {
        for n in line.split_whitespace() {
          board.push(n.parse().unwrap());
        }
      }
      boards.push(board);
    }
    Ok(Parsed { calls, boards })
  }

  fn part1(&self, parsed: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(play(parsed, true))
  }

  fn part2(&self, parsed: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(play(parsed, false))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 4)
}
