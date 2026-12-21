use advent_lib::runner::{Day, PartId};
use anyhow::{Result, bail};

type P1Out = usize;
type P2Out = usize;
type Parsed = (usize, usize);

const MODULO: usize = 2020_12_27;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok((lines[0].parse().unwrap(), lines[1].parse().unwrap()))
  }

  // Surprisingly enough, brute force is plenty fast for this.
  fn part1(&self, &(pk0, pk1): &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut pub0 = 1;
    let mut pub1 = 1;
    let mut ek0 = 1;
    let mut ek1 = 1;
    for _ in 0..10_000_000 {
      pub0 = (pub0 * 7) % MODULO;
      pub1 = (pub1 * 7) % MODULO;
      ek0 = (ek0 * pk0) % MODULO;
      ek1 = (ek1 * pk1) % MODULO;
      if pub0 == pk1 {
        return Ok(ek0);
      } else if pub1 == pk0 {
        return Ok(ek1);
      }
    }
    bail!("Failed to find");
  }

  fn part2(&self, _lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    // Final puzzle of the year has no second part. Happy holidays!
    Ok(0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 25)
}
