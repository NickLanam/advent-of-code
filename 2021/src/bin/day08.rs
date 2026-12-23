use advent_lib::runner::{Day, PartId};
use anyhow::Result;

type P1Out = usize;
type P2Out = usize;
type Parsed = Vec<(Vec<u8>, Vec<u8>)>;

fn wires_to_u8(wires: &str) -> u8 {
  let mut out: u8 = 0;
  for (ch, bit) in [
    ('a', 0b0000_0001),
    ('b', 0b0000_0010),
    ('c', 0b0000_0100),
    ('d', 0b0000_1000),
    ('e', 0b0001_0000),
    ('f', 0b0010_0000),
    ('g', 0b0100_0000),
  ] {
    if wires.contains(ch) {
      out |= bit;
    }
  }
  out
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          let (rpats, rvals) = line.split_once(" | ").unwrap();
          let patterns = rpats.split(' ').map(wires_to_u8).collect();
          let values = rvals.split(' ').map(wires_to_u8).collect();
          (patterns, values)
        })
        .collect(),
    )
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    let mut found = [0_usize; 4];
    for (_, values) in lines.iter() {
      for (i, &s) in [2, 4, 3, 7].iter().enumerate() {
        found[i] += values.iter().filter(|&&v| v.count_ones() == s).count();
      }
    }
    Ok(found.iter().sum())
  }

  fn part2(&self, lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    let mut out = 0;

    for (patterns, values) in lines.iter() {
      // Mark the digits that we can identify trivially, then use those to identify the rest.
      let mut ids: [Option<u8>; 10] = [
        None, // 0: Ambiguous - 6 segments
        patterns.iter().find(|p| p.count_ones() == 2).copied(),
        None, // 2: Ambiguous - 5 segments
        None, // 3: Ambiguous - 5 segments
        patterns.iter().find(|p| p.count_ones() == 4).copied(),
        None, // 5: Ambiguous - 5 segments
        None, // 6: Ambiguous - 6 segments
        patterns.iter().find(|p| p.count_ones() == 3).copied(),
        patterns.iter().find(|p| p.count_ones() == 7).copied(),
        None, // 9: Ambiguous - 6 segments
      ];

      // 0, 6, and 9 have six segments. 0 and 9 have top-right and botom-right; 6 lacks top-right.
      ids[6] = patterns
        .iter()
        .find(|&&p| p.count_ones() == 6 && !ids[1].is_some_and(|id| (id & p) == id))
        .copied();

      // Bottom-right is set in every pattern EXCEPT 2.
      let bottom_right_bit = (0..7)
        .find(|pos| {
          patterns
            .iter()
            .filter(|&&pat| (pat & (1 << pos)) == 0)
            .count()
            == 1
        })
        .unwrap();
      ids[2] = patterns
        .iter()
        .find(|&&p| (p & (1 << bottom_right_bit)) == 0)
        .copied();

      // Top-right is the only segment missing in 6.
      let top_right_bit = (0..7)
        .find(|pos| ids[6].is_some_and(|id| (id & (1 << pos)) == 0))
        .unwrap();

      // 2, 3, and 5 each have five segments. Among them, 5 doesn't have the top-right segment.
      ids[5] = patterns
        .iter()
        .find(|&&p| p.count_ones() == 5 && (p & (1 << top_right_bit)) == 0)
        .copied();

      // We now know 2 and 5, and 3 is the only 5-segment pattern left.
      ids[3] = patterns
        .iter()
        .find(|&&p| p.count_ones() == 5 && p != ids[2].unwrap() && p != ids[5].unwrap())
        .copied();

      // Bottom-left is set in 2 and 0, but not in 3 or 9. This lets us finish the map.
      let bottom_left_bit = (0..7)
        .find(|pos| (ids[2].unwrap() & (1 << pos)) > 0 && (ids[3].unwrap() & (1 << pos)) == 0)
        .unwrap();
      ids[9] = patterns
        .iter()
        .find(|&&p| {
          p.count_ones() == 6 && p != ids[3].unwrap() && (p & (1 << bottom_left_bit)) == 0
        })
        .copied();
      ids[0] = patterns
        .iter()
        .find(|&&p| {
          p.count_ones() == 6
            && p != ids[3].unwrap()
            && p != ids[6].unwrap()
            && p != ids[9].unwrap()
        })
        .copied();

      // We now should have all of them identified, and thus can render this display.
      let mut line_out = 0;
      for &value in values.iter() {
        line_out *= 10;
        line_out += ids.iter().position(|pos| pos.unwrap() == value).unwrap();
      }
      out += line_out;
    }

    Ok(out)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 8)
}
