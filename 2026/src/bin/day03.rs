use advent_lib::{
  grid::Infinite2dSet,
  runner::{Day, PartId},
};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = (i32, i32, Infinite2dSet);

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let h = lines.len() as i32;
    let w = lines[0].len() as i32;
    Ok((
      w,
      h,
      Infinite2dSet::from_input_lines(&lines, |ch| ch == '#'),
    ))
  }

  fn part1(&self, (w, h, grid): &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut found = 0;
    for x1 in 0..(*w - 1) {
      for y1 in 0..(*h - 1) {
        if !grid.contains(x1, y1) {
          continue;
        }
        for x2 in (x1 + 1)..*w {
          let d = x2 - x1;
          let y2 = y1 + d;
          if grid.contains(x2, y1) && grid.contains(x1, y2) && grid.contains(x2, y2) {
            found += 1;
          }
        }
      }
    }
    Ok(found)
  }

  fn part2(&self, (w, h, grid): &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut found = 0;
    for x1 in 0..(*w - 1) {
      for y1 in 0..(*h - 1) {
        if !grid.contains(x1, y1) {
          continue;
        }
        for x2 in (x1 + 1)..*w {
          for y2 in y1..*h {
            if !grid.contains(x2, y2) {
              continue;
            }
            let dx = x2 - x1;
            let dy = y2 - y1;
            let x3 = x1 - dy;
            let y3 = y1 + dx;
            let x4 = x3 + dx;
            let y4 = y3 + dy;
            if grid.contains(x3, y3) && grid.contains(x4, y4) {
              found += 1;
            }
          }
        }
      }
    }
    Ok(found)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 3)
}
