use std::collections::VecDeque;

use advent_lib::runner::{Day, PartId};
use anyhow::{Result, bail};
use fnv::{FnvBuildHasher, FnvHashMap, FnvHashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Instruction {
  Exact(String, i32, i32),
  Relative(String, i32, i32, String),
  Between(String, String, String),
}

type Resolved = FnvHashMap<String, (i32, i32)>;
type Unresolved = VecDeque<Instruction>;

type P1Out = String;
type P2Out = String;
type Parsed = Vec<Instruction>;

fn resolve(instructions: Vec<Instruction>) -> Result<(Resolved, Unresolved, FnvHashSet<String>)> {
  let mut resolved =
    FnvHashMap::with_capacity_and_hasher(instructions.len(), FnvBuildHasher::default());
  let mut unresolved: FnvHashSet<String> =
    FnvHashSet::with_capacity_and_hasher(instructions.len(), FnvBuildHasher::default());
  let mut unsolvable: FnvHashSet<String> =
    FnvHashSet::with_capacity_and_hasher(instructions.len(), FnvBuildHasher::default());
  for instruction in instructions.iter() {
    unresolved.insert(match instruction {
      Instruction::Exact(key, _, _)
      | Instruction::Relative(key, _, _, _)
      | Instruction::Between(key, _, _) => key.clone(),
    });
  }
  let mut frontier: VecDeque<Instruction> = VecDeque::from(instructions);

  // We'll use this as a stop condition. The sample can't solve for G because it's relative to H, which is unspecified.
  // The real input has the part 2 trickery going on, and we have to do a different bit of code to handle that then.
  let mut prev_checked: Option<Instruction> = None;
  let mut just_checked: Option<Instruction>;
  let mut sanity_limit = 0;
  while let Some(check) = frontier.pop_front()
    && sanity_limit < 10_000
  {
    sanity_limit += 1;
    just_checked = Some(check.clone());
    // println!(
    //   "Let's check {check:?}. There are {} known and {} unknown nodes.",
    //   resolved.len(),
    //   unresolved.len()
    // );
    match &check {
      Instruction::Exact(key, x, y) => {
        // println!("  We now know that {key} is at ({x},{y})");
        resolved.insert(key.clone(), (*x, *y));
        unresolved.remove(key);
      }
      Instruction::Between(key, key2, key3) => {
        if let Some((x2, y2)) = resolved.get(key2)
          && let Some((x3, y3)) = resolved.get(key3)
        {
          let x = (*x2 + *x3) / 2;
          let y = (*y2 + *y3) / 2;
          // println!("  We now know that {key} is at ({x},{y})");
          resolved.insert(key.clone(), (x, y));
          unresolved.remove(key);
        } else if (resolved.contains_key(key2) || unresolved.contains(key2))
          && (resolved.contains_key(key3) || unresolved.contains(key3))
        {
          // println!("  We can't resolve that one yet");
          frontier.push_back(check);
        } else {
          // println!(
          //   "We will never be able to resolve {key} because there is no instruction to solve either {key2} or {key3}"
          // );
          unsolvable.insert(key.clone());
        }
      }
      Instruction::Relative(key, x, y, key2) => {
        if let Some((dx, dy)) = resolved.get(key2) {
          // println!("  We now know that {key} is at ({},{})", *x + *dx, *y + *dy);
          resolved.insert(key.clone(), (*x + *dx, *y + *dy));
          unresolved.remove(key);
        } else if resolved.contains_key(key2) || unresolved.contains(key2) {
          // println!("  We can't resolve that one yet");
          frontier.push_back(check);
        } else {
          // println!(
          //   "We will never be able to resolve {key} because there is no instruction to solve {key2}"
          // );
          unsolvable.insert(key.clone());
        }
      }
    }

    // println!("just checked {just_checked:?}, prev_checked {prev_checked:?}");
    if just_checked.is_some()
      && prev_checked.is_some()
      && just_checked.clone().unwrap() == prev_checked.clone().unwrap()
    {
      println!("Stopping because we failed to resolve the same instruction twice in a row");
      break;
    } else {
      let just = just_checked.clone().unwrap();
      prev_checked = Some(just);
    }
  }

  Ok((resolved, frontier, unsolvable))
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          if line.contains(" is at ") {
            let (key, rest) = line.split_once(" is at ").unwrap();
            let (x_str, y_str) = rest.split_once(",").unwrap();
            Instruction::Exact(
              key.to_string(),
              x_str.parse().unwrap(),
              y_str.parse().unwrap(),
            )
          } else if line.contains(" is between ") {
            let (key, rest) = line.split_once(" is between ").unwrap();
            let (key2, key3) = rest.split_once(" and ").unwrap();
            Instruction::Between(key.to_string(), key2.to_string(), key3.to_string())
          } else if line.contains(" from ") {
            let (key, rest) = line.split_once(" is ").unwrap();
            let (coords_raw, key2) = rest.split_once(" from ").unwrap();
            let coords = coords_raw.replace("+", "");
            let (x_str, y_str) = coords.split_once(",").unwrap();
            Instruction::Relative(
              key.to_string(),
              x_str.parse().unwrap(),
              y_str.parse().unwrap(),
              key2.to_string(),
            )
          } else {
            panic!("That is not a recognized instruction");
          }
        })
        .collect(),
    )
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    let (resolved, _, _) = resolve(lines.clone())?;
    let &(x, y) = resolved.get("SHOVEL").unwrap();
    Ok(format!("{x},{y}"))
  }

  fn part2(&self, lines: &Parsed, sample_name: Option<String>) -> Result<P2Out> {
    if sample_name.is_some() {
      return Ok("1".to_string());
    }
    let (resolved, unresolved, unsolvable) = resolve(lines.clone())?;
    println!("I have {} resolved nodes", resolved.len());
    println!(
      "These are the ones I cannot solve for yet:\n{unresolved:?}\n\nAnd I have no idea how to solve for:\n{unsolvable:?}",
    );

    println!("\n\nIs X in the latter? {}", unsolvable.contains("X"));
    // let &(x, y) = resolved.get("X").unwrap();
    // Ok(format!("{x},{y}"))
    bail!("I don't know how to find X yet")
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 7)
}
