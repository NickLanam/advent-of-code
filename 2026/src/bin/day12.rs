use std::{collections::VecDeque, fmt::Display};

use advent_lib::{
  direction::CardinalDirection,
  grid::Infinite2dGrid,
  runner::{Day, PartId},
};
use anyhow::{Context, Result};
use fnv::{FnvBuildHasher, FnvHashMap};

type Pos = ((i32, i32), CardinalDirection);

struct RoomDef {
  id: char,
  dim: usize,
  r_layout: Vec<Vec<char>>,
  m_layout: Vec<Vec<bool>>,
  /// N<->E, N<->S, N<->W, E<->S, E<->W, S<->W.
  m_costs: [Option<usize>; 6],
}
impl RoomDef {
  fn new(id: char, r_layout: Vec<Vec<char>>, m_layout: Vec<Vec<bool>>) -> Self {
    // Observation: in both the sample and the real input, the only entrances/exits
    // on the mundane versions of a tile are at the cardinals.
    // So, if we pre-compute the path lengths from those four nodes to each other,
    // we turn a mundane tile into a single node with directed edge weights.
    let dim = m_layout.len();
    let xy_max = (dim - 1) as i32;
    let xy_mid = xy_max / 2;

    let pos_n = (xy_mid, 0);
    let pos_e = (xy_max, xy_mid);
    let pos_s = (xy_mid, xy_max);
    let pos_w = (0, xy_mid);
    let cost_maps: Vec<Infinite2dGrid<usize>> = [pos_n, pos_e, pos_s]
      .iter()
      .map(|&(sx, sy)| {
        // BFS fill to the rest of the grid (at least what's reachable). Costs are all 1 at this layer.
        // We'll only be keeping the cost to get from the cardinals to each other after this.
        let mut dist = Infinite2dGrid::<usize>::new((xy_mid * xy_mid) as usize);
        dist.insert(sx, sy, 0);
        let mut frontier: VecDeque<(i32, i32, usize)> = VecDeque::from([(sx, sy, 0)]);

        while let Some((x, y, cost)) = frontier.pop_front() {
          for (nx, ny) in [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)] {
            if nx < 0 || nx > xy_max || ny < 0 || ny > xy_max || !m_layout[ny as usize][nx as usize]
            {
              continue;
            }
            let entry = dist.entry(nx, ny).or_insert(usize::MAX);
            if cost + 1 < *entry {
              *entry = cost + 1;
              frontier.push_back((nx, ny, cost + 1));
            }
          }
        }

        dist
      })
      .collect();

    // Pre-computing this let us build up layers of cached pathfinding information later.
    // N<->E, N<->S, N<->W, E<->S, E<->W, S<->W.
    let m_costs: [Option<usize>; 6] = [
      cost_maps[0].get(pos_e.0, pos_e.1).copied(),
      cost_maps[0].get(pos_s.0, pos_s.1).copied(),
      cost_maps[0].get(pos_w.0, pos_w.1).copied(),
      cost_maps[1].get(pos_s.0, pos_s.1).copied(),
      cost_maps[1].get(pos_w.0, pos_w.1).copied(),
      cost_maps[2].get(pos_w.0, pos_w.1).copied(),
    ];

    RoomDef {
      id,
      dim,
      r_layout,
      m_layout,
      m_costs,
    }
  }

  /// Similar to how mundane cost was calculated. Turns out that recursive layers match the same
  /// assumptions as the mundane layers, so we can build an entire layer from the previous one with Dijkstra's.
  fn pathfind_from_layer(
    &self,
    prev_dist: &FnvHashMap<char, [Option<usize>; 6]>,
  ) -> [Option<usize>; 6] {
    let xy_max = (self.dim - 1) as i32;
    let xy_mid = xy_max / 2;

    // Still N<->E, N<->S, N<->W, E<->S, E<->W, S<->W.
    let pos_n: Pos = ((xy_mid, 0), CardinalDirection::N);
    let pos_e: Pos = ((xy_max, xy_mid), CardinalDirection::E);
    let pos_s: Pos = ((xy_mid, xy_max), CardinalDirection::S);
    let pos_w: Pos = ((0, xy_mid), CardinalDirection::W);

    let cost_maps: Vec<FnvHashMap<Pos, usize>> = [pos_n, pos_e, pos_s]
      .iter()
      .map(|&((sx, sy), sd)| {
        let mut dist = FnvHashMap::<Pos, usize>::with_capacity_and_hasher(
          (xy_mid * xy_mid) as usize,
          FnvBuildHasher::default(),
        );
        dist.insert(((sx, sy), sd), 0);

        let mut frontier: VecDeque<(i32, i32, CardinalDirection, usize)> =
          VecDeque::from([(sx, sy, sd, 0)]);

        while let Some((x, y, d, cost)) = frontier.pop_front() {
          let prev_cost_map = prev_dist
            .get(&self.r_layout[y as usize][x as usize])
            .unwrap();

          // How much would it cost to get to the mirror edge direction on the neighbor tile from here?
          let to_n: Option<usize> = match d {
            CardinalDirection::N => Some(cost + 1),
            CardinalDirection::E => prev_cost_map[0].map(|p| cost + p + 1),
            CardinalDirection::S => prev_cost_map[1].map(|p| cost + p + 1),
            CardinalDirection::W => prev_cost_map[2].map(|p| cost + p + 1),
          };
          let to_e: Option<usize> = match d {
            CardinalDirection::N => prev_cost_map[0].map(|p| cost + p + 1),
            CardinalDirection::E => Some(cost + 1),
            CardinalDirection::S => prev_cost_map[3].map(|p| cost + p + 1),
            CardinalDirection::W => prev_cost_map[4].map(|p| cost + p + 1),
          };
          let to_s: Option<usize> = match d {
            CardinalDirection::N => prev_cost_map[1].map(|p| cost + p + 1),
            CardinalDirection::E => prev_cost_map[3].map(|p| cost + p + 1),
            CardinalDirection::S => Some(cost + 1),
            CardinalDirection::W => prev_cost_map[5].map(|p| cost + p + 1),
          };
          let to_w: Option<usize> = match d {
            CardinalDirection::N => prev_cost_map[2].map(|p| cost + p + 1),
            CardinalDirection::E => prev_cost_map[4].map(|p| cost + p + 1),
            CardinalDirection::S => prev_cost_map[5].map(|p| cost + p + 1),
            CardinalDirection::W => Some(cost + 1),
          };

          // We now know how much it costs to get to each edge of this tile and cross over to the next.
          // For each of those (nx, ny, nd) triplets, if that's the best cost to reach it so far, update dist and frontier.
          // Keep in mind that we can get None for paths that aren't reachable, we can't do anything with those!
          for (nx, ny, nd, nc) in [
            // Moving to the next tile
            (x, y - 1, CardinalDirection::S, to_n),
            (x + 1, y, CardinalDirection::W, to_e),
            (x, y + 1, CardinalDirection::N, to_s),
            (x - 1, y, CardinalDirection::E, to_w),
            // Moving to the other spaces in this tile
            (x, y, CardinalDirection::N, to_n.map(|n| n - 1)),
            (x, y, CardinalDirection::E, to_e.map(|n| n - 1)),
            (x, y, CardinalDirection::S, to_s.map(|n| n - 1)),
            (x, y, CardinalDirection::W, to_w.map(|n| n - 1)),
          ] {
            let Some(nc) = nc else {
              continue;
            };
            if nx < 0 || nx > xy_max || ny < 0 || ny > xy_max {
              continue;
            }
            let entry = dist.entry(((nx, ny), nd)).or_insert(usize::MAX);
            if nc < *entry {
              *entry = nc;
              frontier.push_back((nx, ny, nd, nc));
            }
          }
        }

        dist
      })
      .collect();

    // N<->E, N<->S, N<->W, E<->S, E<->W, S<->W.
    let r_costs: [Option<usize>; 6] = [
      cost_maps[0].get(&pos_e).copied(),
      cost_maps[0].get(&pos_s).copied(),
      cost_maps[0].get(&pos_w).copied(),
      cost_maps[1].get(&pos_s).copied(),
      cost_maps[1].get(&pos_w).copied(),
      cost_maps[2].get(&pos_w).copied(),
    ];

    r_costs
  }
}
impl From<&str> for RoomDef {
  fn from(plain: &str) -> Self {
    let groups: Vec<&str> = plain.splitn(3, "\n\n").collect();
    let [id_line, r_lines, m_lines] = groups.as_slice() else {
      panic!("Groups did not split properly");
    };

    RoomDef::new(
      id_line.chars().nth(6).unwrap(),
      r_lines
        .split("\n")
        .map(|r_line| r_line.chars().collect())
        .collect(),
      m_lines
        .split("\n")
        .map(|m_line| m_line.chars().map(|ch| ch == '.').collect())
        .collect(),
    )
  }
}
impl Display for RoomDef {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let _ = writeln!(f, "Room {}; costs {:?}", self.id, self.m_costs);
    for y in 0..self.r_layout.len() {
      for ch in self.r_layout[y].iter() {
        let _ = write!(f, "{ch}");
      }
      let _ = write!(f, "    ");
      for &pathable in self.m_layout[y].iter() {
        let _ = write!(f, "{}", if pathable { '.' } else { '#' });
      }
      let _ = writeln!(f);
    }
    std::fmt::Result::Ok(())
  }
}

type P1Out = usize;
type P2Out = usize;
type Parsed = FnvHashMap<char, RoomDef>;

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    Ok(
      lines
        .join("\n")
        .split("\n\n\n")
        .map(RoomDef::from)
        .map(|rd| (rd.id, rd))
        .collect(),
    )
  }

  fn part1(&self, rooms: &Parsed, _: Option<String>) -> Result<P1Out> {
    // This stores the known [Option<usize>; 6] of each tile at the last layer of expanion that we did.
    // Initially, that's the mundane costs of every tile (layer 0). Layer 1 does the same pathfinding on that
    // that we did to create layer 0 in the first place, then layer 2 is built from layer 1, and so on.
    // This works in part because the observation that every mundane tile only has four valid entrances, always at
    // the center of each edge, is also true when recursing outward... so it's just running the same code 8 times.
    let mut dist: FnvHashMap<char, [Option<usize>; 6]> =
      rooms.iter().map(|(id, room)| (*id, room.m_costs)).collect();

    // Puzzle asks that we START with the recursive layout of T, so we have to iterate 9 times rather than 8.
    for _layer_num in 0..=8 {
      dist = rooms
        .iter()
        .map(|(id, room)| (*id, room.pathfind_from_layer(&dist)))
        .collect();
    }

    // Now that we've done the entire recursion... the answer is the cost of the E<->W trip.
    dist
      .get(&'T')
      .and_then(|&costs| costs[4])
      .context("No path found")
  }

  fn part2(&self, _: &Parsed, _: Option<String>) -> Result<P2Out> {
    // Final day, as always, has no part 2. Happy holidays!
    Ok(0)
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 12)
}
