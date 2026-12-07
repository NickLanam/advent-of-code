use advent_lib::runner::{Day, PartId};
use anyhow::Result;
use fnv::{FnvBuildHasher, FnvHashMap};
use z3::{Solver, ast::Real};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Instruction {
  Exact(String, i32, i32),
  Relative(String, i32, i32, String),
  Between(String, String, String),
}

impl From<&String> for Instruction {
  fn from(line: &String) -> Self {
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
  }
}

type P1Out = String;
type P2Out = String;
type Parsed = Vec<String>;

fn solve_for(lines: &[String], target: &str) -> (i64, i64) {
  let solver = Solver::new();

  // Vars are coordinates (two integers), but should check if these need to be floating point to avoid rounding issues later.
  // Very well may be the case.
  let mut vars: FnvHashMap<String, (Real, Real)> =
    FnvHashMap::with_capacity_and_hasher(lines.len(), FnvBuildHasher::default());

  let instructions: Vec<Instruction> = lines.iter().map(Instruction::from).collect();

  // Create all of the variables as we encounter them, and the constraints for the variables of each instruction.
  for inst in instructions.iter() {
    match inst {
      Instruction::Exact(key, x, y) => {
        let var = vars.entry(key.clone()).or_insert((
          Real::fresh_const(format!("{key}_x").as_str()),
          Real::fresh_const(format!("{key}_y").as_str()),
        ));
        solver.assert(var.0.eq(Real::from_rational(*x as i64, 1)));
        solver.assert(var.1.eq(Real::from_rational(*y as i64, 1)));
      }
      Instruction::Between(a, b, c) => {
        vars.entry(a.clone()).or_insert((
          Real::fresh_const(format!("{a}_x").as_str()),
          Real::fresh_const(format!("{a}_y").as_str()),
        ));
        vars.entry(b.clone()).or_insert((
          Real::fresh_const(format!("{b}_x").as_str()),
          Real::fresh_const(format!("{b}_y").as_str()),
        ));
        vars.entry(c.clone()).or_insert((
          Real::fresh_const(format!("{c}_x").as_str()),
          Real::fresh_const(format!("{c}_y").as_str()),
        ));

        let var_a = vars.get(a).unwrap();
        let var_b = vars.get(b).unwrap();
        let var_c = vars.get(c).unwrap();

        solver.assert(
          var_a
            .0
            .eq((&var_b.0 + &var_c.0) / Real::from_rational(2, 1)),
        );
        solver.assert(
          var_a
            .1
            .eq((&var_b.1 + &var_c.1) / Real::from_rational(2, 1)),
        );
      }
      Instruction::Relative(a, dx, dy, b) => {
        vars.entry(a.clone()).or_insert((
          Real::fresh_const(format!("{a}_x").as_str()),
          Real::fresh_const(format!("{a}_y").as_str()),
        ));
        vars.entry(b.clone()).or_insert((
          Real::fresh_const(format!("{b}_x").as_str()),
          Real::fresh_const(format!("{b}_y").as_str()),
        ));

        let var_a = vars.get(a).unwrap();
        let var_b = vars.get(b).unwrap();

        solver.assert(var_a.0.eq(&var_b.0 + Real::from_rational(*dx as i64, 1)));
        solver.assert(var_a.1.eq(&var_b.1 + Real::from_rational(*dy as i64, 1)));
      }
    }
  }

  // Then we should only have one solution for the target variable.
  let (x_var, y_var) = vars.get(target).unwrap();
  if let Some(solution) = solver.solutions([x_var, y_var], false).take(1).next() {
    let solution: Vec<i64> = solution
      .iter()
      .map(Real::as_rational)
      .map(Option::unwrap)
      .map(|(n, _d)| n)
      .collect();
    let x = solution[0];
    let y = solution[1];
    (x, y)
  } else {
    unreachable!("No solution found");
  }
}

struct AdventSolver;
impl Day<Parsed, P1Out, P2Out> for AdventSolver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(lines)
  }

  fn part1(&self, lines: &Parsed, _: Option<String>) -> Result<P1Out> {
    let (x, y) = solve_for(lines, "SHOVEL");
    Ok(format!("{x},{y}"))
  }

  fn part2(&self, lines: &Parsed, _: Option<String>) -> Result<P2Out> {
    let (x, y) = solve_for(lines, "X");
    Ok(format!("{x},{y}"))
  }
}

fn main() -> Result<()> {
  AdventSolver {}.run(2026, 7)
}
