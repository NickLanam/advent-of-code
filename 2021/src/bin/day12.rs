use advent_lib::runner::{Day, PartId};
use anyhow::Result;
use fnv::{FnvBuildHasher, FnvHashMap};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Cave {
  Start,
  End,
  Small(u16),
  Large(u16),
}

impl From<&str> for Cave {
  fn from(value: &str) -> Self {
    if value == "start" {
      Cave::Start
    } else if value == "end" {
      Cave::End
    } else {
      let mut id = 0;
      for ch in value.chars() {
        id <<= 8;
        id += ch as u8 as u16;
      }
      if value.chars().next().unwrap().is_uppercase() {
        Cave::Large(id)
      } else {
        Cave::Small(id)
      }
    }
  }
}

type P1Out = usize;
type P2Out = usize;
type Parsed = FnvHashMap<Cave, Vec<Cave>>;

fn traverse(map: &Parsed, allow_extra: bool) -> usize {
  let mut paths = 0;
  let mut pending: Vec<Vec<Cave>> = vec![vec![Cave::Start]];

  let mut lim = 1_000_000;
  while let Some(look) = pending.pop() {
    lim -= 1;
    if lim == 0 {
      panic!("It took over a million tries, something is incorrect");
    }
    let options: Vec<Cave> = map
      .get(look.last().unwrap())
      .unwrap()
      .iter()
      .filter(|&&k| {
        if allow_extra {
          let existing: Vec<Cave> = look
            .iter()
            .enumerate()
            .filter_map(|(i, &e)| {
              if matches!(e, Cave::Small(_)) && look.iter().skip(i + 1).any(|&f| f == e) {
                Some(e)
              } else {
                None
              }
            })
            .collect();
          if existing.len() > 0 && look.contains(&k) && !matches!(k, Cave::Large(_)) {
            false
          } else {
            k != Cave::Start && !existing.contains(&k)
          }
        } else {
          k != Cave::Start && (matches!(k, Cave::Large(_)) || !look.contains(&k))
        }
      })
      .copied()
      .collect();

    for &next in options.iter() {
      let mut new_path = look.clone();
      new_path.push(next);
      if next == Cave::End {
        paths += 1;
      } else {
        pending.push(new_path);
      }
    }
  }

  paths
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let mut map: FnvHashMap<Cave, Vec<Cave>> =
      FnvHashMap::with_capacity_and_hasher(lines.len(), FnvBuildHasher::default());
    for line in lines.iter() {
      let (l, r) = line.split_once('-').unwrap();
      let a: Cave = l.into();
      let b: Cave = r.into();
      map.entry(a).or_default().push(b);
      map.entry(b).or_default().push(a);
    }
    Ok(map)
  }

  fn part1(&self, map: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(traverse(map, false))
  }

  fn part2(&self, map: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(traverse(map, true))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 12)
}
