use advent_lib::runner::{Day, PartId};
use anyhow::{Result, bail};
use fnv::{FnvBuildHasher, FnvHashMap, FnvHashSet};

type P1Out = usize;
type P2Out = String;
type Parsed = Vec<(Vec<String>, Vec<String>)>;

fn identify_all_ingredient_to_allergen(
  recipes: &Parsed,
) -> Result<FnvHashMap<String, Option<String>>> {
  // allergen -> list of each ingredient that MAY contain it, and how many times that association is found
  let mut frequency = FnvHashMap::<String, FnvHashMap<String, usize>>::with_capacity_and_hasher(
    recipes.len(),
    FnvBuildHasher::default(),
  );

  let mut unknown_ingredients =
    FnvHashSet::with_capacity_and_hasher(recipes.len(), FnvBuildHasher::default());

  for (ingredients, allergens) in recipes {
    for allergen in allergens.iter() {
      let allergen_entry =
        frequency
          .entry(allergen.clone())
          .or_insert(FnvHashMap::with_capacity_and_hasher(
            ingredients.len(),
            FnvBuildHasher::default(),
          ));
      for ingredient in ingredients.iter() {
        let ingredient_entry = allergen_entry.entry(ingredient.clone()).or_insert(0);
        *ingredient_entry += 1;
        unknown_ingredients.insert(ingredient.clone());
      }
    }
  }

  // Once we've built the frequency graph, we can identify allergens by first picking the ingredient
  // that shows up the most times for that allergen, and removing both of them from consideration.
  // Repeat this until there's nothing left to identify, and put the remaining ingredients with None
  // as their allergens in `found` so that part 1 can be solved.

  // Keys are ingredients, values are the allergen they must contain (if there is one).
  // Part 1 only cares about the ones which don't. I sure hope Part 2 wants the whole solution.
  let mut found = FnvHashMap::with_capacity_and_hasher(recipes.len(), FnvBuildHasher::default());

  // Find an allergen who has seen one ingredient more than any other (no ties). If we can't, that's an error.
  // Mark that ingredient for that allergen; remove that allergen from frequency, and remove that ingredient
  // from the other entries in frequency, then repeat until frequency is empty.
  while !frequency.is_empty() {
    let mut found_allergen: Option<String> = None;
    let mut found_ingredient: Option<String> = None;
    'scan: for (allergen, options) in frequency.iter() {
      // Check if there an an option that has a higher count than the rest (no ties).
      // If so, that's a found allergen->ingredient pairing and we can stop this scan.
      let mut sorted: Vec<(&String, &usize)> = options.iter().collect();
      sorted.sort_by_key(|(_ingredient, count)| usize::MAX - **count);
      match sorted.len() {
        0 => {
          bail!("Allergen {allergen} has no ingredients remaining that could contain it!");
        }
        1 => {
          found_allergen = Some(allergen.clone());
          found_ingredient = Some(sorted[0].0.clone());
          break 'scan;
        }
        2.. if sorted[0].1 > sorted[1].1 => {
          found_allergen = Some(allergen.clone());
          found_ingredient = Some(sorted[0].0.clone());
          break 'scan;
        }
        _ => {
          // Nothing to do, this allergen cannot yet be fully identified.
        }
      }
    }

    if let Some(found_allergen) = found_allergen
      && let Some(found_ingredient) = found_ingredient
    {
      // We've identified a pairing!
      found.insert(found_ingredient.clone(), Some(found_allergen.clone()));
      // We also remove that allergen from frequency (as we've identified it), as well
      // as remove that ingredient from the remaining frequency graph.
      frequency.remove(&found_allergen);
      unknown_ingredients.remove(&found_ingredient);
      for options in frequency.values_mut() {
        options.remove(&found_ingredient);
      }
    } else {
      bail!("There is an unidentified allergen");
    }
  }

  // Then, find any ingredients that we didn't assign to an allergen, and put those in found as None.
  // Part 1 needs this, and it's easy to keep track of.
  for ingredient in unknown_ingredients {
    found.insert(ingredient, None);
  }

  Ok(found)
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .iter()
        .map(|line| {
          let (left, right) = line[0..(line.len() - 1)].split_once(" (contains ").unwrap();
          let ingredients: Vec<String> = left.split(' ').map(|s| s.to_string()).collect();
          let allergens: Vec<String> = right.split(", ").map(|s| s.to_string()).collect();
          (ingredients, allergens)
        })
        .collect(),
    )
  }

  fn part1(&self, recipes: &Parsed, _: Option<String>) -> Result<P1Out> {
    let identities = identify_all_ingredient_to_allergen(recipes)?;

    let mut appearances = 0;
    for (safe_ingredient, _) in identities
      .iter()
      .filter(|(_ingredient, allergen)| allergen.is_none())
    {
      for (ingredients, _) in recipes.iter() {
        if ingredients.contains(safe_ingredient) {
          appearances += 1;
        }
      }
    }

    Ok(appearances)
  }

  fn part2(&self, recipes: &Parsed, _: Option<String>) -> Result<P2Out> {
    let identities = identify_all_ingredient_to_allergen(recipes)?;

    let mut sorted: Vec<(String, String)> = identities
      .iter()
      .filter(|(_ingredient, allergen)| allergen.is_some())
      .map(|(i, a)| (i.clone(), a.clone().unwrap()))
      .collect();

    sorted.sort_by_key(|(_i, a)| a.clone());

    Ok(
      sorted
        .iter()
        .map(|(i, _a)| i.as_str())
        .collect::<Vec<&str>>()
        .join(","),
    )
  }
}

fn main() -> Result<()> {
  Solver {}.run(2020, 21)
}
