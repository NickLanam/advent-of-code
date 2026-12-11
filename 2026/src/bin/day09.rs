use advent_lib::{
  grid::Infinite2dGrid,
  runner::{Day, PartId},
};
use anyhow::Result;

const N: u8 = 0x01;
const E: u8 = 0x02;
const S: u8 = 0x04;
const W: u8 = 0x08;
const B: u8 = 0xF0;

fn to_tile(ch: char) -> u8 {
  match ch {
    '#' => B,
    '.' => 0,
    '|' => N | S,
    '-' => E | W,
    'F' => S | E,
    '7' => S | W,
    'L' => N | E,
    'J' => N | W,
    _ => panic!("Unrecognized input character: {ch}"),
  }
}

fn opposite(t: u8) -> u8 {
  match t {
    N => S,
    E => W,
    S => N,
    W => E,
    _ => panic!("You can't flip a non-cardinal like that"),
  }
}

fn navigate(x_in: i32, y_in: i32, connected_to: u8, grid: &Infinite2dGrid<u8>) -> u8 {
  let mut x = x_in;
  let mut y = y_in;
  let mut c = connected_to;
  loop {
    let (dx, dy) = match c {
      N => (0, -1),
      E => (1, 0),
      S => (0, 1),
      W => (-1, 0),
      _ => panic!("connected_to was not a cardinal direction"),
    };
    x += dx;
    y += dy;
    let &t = grid.get(x, y).unwrap_or(&B);
    if t == 0 {
      break;
    }
    c = t ^ opposite(c);
  }
  for (dir, dx, dy) in [(N, 0, -1), (E, 1, 0), (S, 0, 1), (W, -1, 0)] {
    if y_in + dy == y && x_in + dx == x {
      return dir;
    }
  }
  0
}

fn solve((w, h, init_grid): &Parsed, is_part_2: bool) -> usize {
  let mut grid = init_grid.clone();

  // First, try to transform any unsolved items into solved ones if they could only possibly be one two-connection item.
  // Do this repeatedly until we find no transformations.
  'fill: loop {
    for y in 0..(*h as i32) {
      'scan: for x in 0..(*w as i32) {
        let t = *grid.get(x, y).unwrap_or(&B);
        if t != 0 {
          continue 'scan;
        }
        let mut num_blocked = 0;
        let mut blocked_by = 0_u8;
        let mut num_connected = 0;
        let mut connected_to = 0_u8;

        for (dir, dx, dy) in [(N, 0, -1), (E, 1, 0), (S, 0, 1), (W, -1, 0)] {
          let &t2 = grid.get(x + dx, y + dy).unwrap_or(&B);
          if t2 != 0 {
            if (t2 & opposite(dir)) != 0 {
              connected_to |= dir;
              num_connected += 1;
            } else {
              blocked_by |= dir;
              num_blocked += 1;
            }
          }
        }

        if is_part_2 && num_connected == num_blocked && num_blocked == 1 {
          let nav = navigate(x, y, connected_to, &grid);
          if nav != 0 {
            blocked_by |= nav;
            num_blocked = 2;
          }
        }

        if num_connected == 2 {
          grid.insert(x, y, connected_to);
          continue 'fill;
        } else if num_blocked == 2 {
          grid.insert(x, y, 15 ^ blocked_by);
          continue 'fill;
        }
      }
    }
    // If we get here, we didn't change anything in the loop
    break;
  }

  // Now calculate the score.
  let mut score = 0;
  for y in 0..(*h as i32) {
    for x in 0..(*w as i32) {
      let t = grid.get(x, y).unwrap();
      let pf = 1 + (1_000 * (x as usize)) + (y as usize);
      score += pf
        * match *t {
          t if t == (N | S) => 2,
          t if t == (E | W) => 3,
          t if t == (S | E) => 5,
          t if t == (S | W) => 7,
          t if t == (N | E) => 11,
          t if t == (N | W) => 13,
          _ => 0,
        };
    }
  }
  score
}

type P1Out = usize;
type P2Out = usize;
type Parsed = (usize, usize, Infinite2dGrid<u8>);

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok((
      lines[0].len(),
      lines.len(),
      Infinite2dGrid::from_input_lines(&lines, to_tile),
    ))
  }

  fn part1(&self, parsed: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(parsed, false))
  }

  fn part2(&self, parsed: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(parsed, true))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 9)
}
