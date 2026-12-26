use advent_lib::runner::{Day, PartId};
use anyhow::Result;
use fnv::{FnvBuildHasher, FnvHashMap};

type P1Out = usize;
type P2Out = usize;
type Parsed = (Vec<char>, FnvHashMap<[char; 2], char>);

/**
 * Rather than trying to keep track of a string that grows 50% larger at every step...
 * - Begin knowing how many matches to each rule there were in the initial string.
 * - For each rule, find the two rules that would trigger in its stead when applying it.
 * - Keep track of how many times each rule would be triggered this way.
 * - Repeat this process at every iteration
 * - We can't reconstruct the final string this way, but that's not what we're tracking.
 */
fn apply(
  rules: &FnvHashMap<[char; 2], char>,
  prev: &FnvHashMap<[char; 2], usize>,
) -> FnvHashMap<[char; 2], usize> {
  let mut next = FnvHashMap::with_capacity_and_hasher(prev.len(), FnvBuildHasher::default());

  for k in prev.keys() {
    let add = *rules.get(k).unwrap();
    let left = [k[0], add];
    let right = [add, k[1]];
    *next.entry(left).or_default() += prev.get(k).unwrap();
    *next.entry(right).or_default() += prev.get(k).unwrap();
  }

  next
}

/**
 * From the number of times each pair exists, we can find the number of times each letter exists.
 * This is as simple as the sum of the count of each rule that it appears in, divided by two, then rounded up if not whole.
 * The request is to then return (# most frequent letter) - (# least frequent number).
 *
 * Why this works:
 * - String 'ABACACDCD'
 * - Pairs: { AB: 1, BA: 1, AC: 2, CA: 1, CD: 2, DC: 1 }
 * - Letters: { A: 3, B: 1, C: 3, D: 2 }
 * - A = (AB + BA + AC + CA = 1 + 1 + 2 + 1 = 5), /2 = 2.5, round up = 3
 * - B = BA / 2 = 0.5, round up = 1
 * - C = (AC + CA + CD + CD = 2 + 1 + 2 + 1 = 6), /2 = 3, round up = 3
 * - D = (CD + DC = 3), /2 = 1.5, round up = 2
 */
fn score(pairings: &FnvHashMap<[char; 2], usize>) -> usize {
  let mut counts: FnvHashMap<char, usize> =
    FnvHashMap::with_capacity_and_hasher(pairings.len(), FnvBuildHasher::default());
  for (&pair, &count) in pairings.iter() {
    *counts.entry(pair[0]).or_default() += count;
    *counts.entry(pair[1]).or_default() += count;
  }

  for n in counts.values_mut() {
    *n = n.div_ceil(2);
  }

  let mut freq: Vec<usize> = counts.values().copied().collect();
  freq.sort();
  freq[0].abs_diff(*freq.last().unwrap()) as usize
}

fn solve((template, rules): &Parsed, steps: usize) -> usize {
  // First, collect the two-character pairs we started with
  let mut pairings: FnvHashMap<[char; 2], usize> =
    FnvHashMap::with_capacity_and_hasher(template.len() * 2, FnvBuildHasher::default());
  for i in 0..(template.len() - 1) {
    let k = [template[i], template[i + 1]];
    if rules.contains_key(&k) {
      *pairings.entry(k).or_default() += 1;
    }
  }

  for _ in 0..steps {
    pairings = apply(rules, &pairings);
  }

  score(&pairings)
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let template = lines[0].chars().collect();
    let rules = lines[2..]
      .iter()
      .map(|line| {
        let (l, r) = line.split_once(" -> ").unwrap();
        let mut input = [' '; 2];
        let mut lch = l.chars();
        input[0] = lch.next().unwrap();
        input[1] = lch.next().unwrap();
        (input, r.chars().next().unwrap())
      })
      .collect();
    Ok((template, rules))
  }

  fn part1(&self, input: &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(solve(input, 10))
  }

  fn part2(&self, input: &Parsed, _: Option<String>) -> Result<P2Out> {
    Ok(solve(input, 40))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2021, 14)
}
