use advent_lib::{
  grid::Infinite2dGrid,
  runner::{Day, PartId},
};
use anyhow::{Result, bail};
use fnv::{FnvBuildHasher, FnvHashMap, FnvHashSet};

type P1Out = usize;
type P2Out = String;
type Parsed = (i32, Infinite2dGrid<usize>);

/// The input defines an entire bidirectional graph, so structure it as a map of node_id -> Vec<neighbor_id>
fn lines_to_graph(lines: &[String]) -> FnvHashMap<usize, Vec<usize>> {
  let mut graph: FnvHashMap<usize, Vec<usize>> =
    FnvHashMap::with_capacity_and_hasher(lines.len(), FnvBuildHasher::default());
  for line in lines.iter() {
    let (l, r) = line.split_once('-').unwrap();
    let from: usize = l.parse().unwrap();
    let to: Vec<usize> = r.split(',').map(|n| n.parse().unwrap()).collect();
    for t in to {
      graph.entry(from).or_default().push(t);
      graph.entry(t).or_default().push(from);
    }
  }
  graph
}

/// Every edge in the graph has the same distance, and all angles are square. That is: we have a grid.
/// Nodes with two neighbors therefore must be corners, and nodes with three must be edges.
/// The orientation is arbitrary; the first corner we find is assumed to be (0, 0) and the first
/// edge we walk from there takes (1, 0). Everything else flows from there.
fn graph_to_grid(graph: &FnvHashMap<usize, Vec<usize>>) -> Result<(i32, Infinite2dGrid<usize>)> {
  // Pick any corner, so we can start building the grid by walking out from there.
  let Some((&first_corner_id, first_corner_neighbors)) =
    graph.iter().find(|(_id, neighbors)| neighbors.len() == 2)
  else {
    bail!("No corners in the original graph?");
  };

  // The grid is assumed to be square, so we can compute the side length trivially.
  let dim = graph.len().isqrt() as i32;

  let mut grid: Infinite2dGrid<usize> = Infinite2dGrid::new(graph.len());
  grid.insert(0, 0, first_corner_id);

  let mut seen: FnvHashSet<usize> =
    FnvHashSet::with_capacity_and_hasher(graph.len(), FnvBuildHasher::default());
  seen.insert(first_corner_id);

  // Follow either of the three-neighbor node lines from that corner to the next, to fill out the first row.
  let (mut node_id, mut neighbors) = (first_corner_id, first_corner_neighbors);
  for x in 1_i32..dim {
    for neighbor_id in neighbors.iter() {
      let Some(candidates) = graph.get(neighbor_id) else {
        bail!("No neighbors after the corner?")
      };
      if !seen.contains(neighbor_id) && candidates.len() <= 3 {
        node_id = *neighbor_id;
        neighbors = candidates;
        break;
      }
    }
    grid.insert(x, 0, node_id);
    seen.insert(node_id);
  }

  // Now fill in the rest of the grid.
  for y in 1_i32..dim {
    for x in 0_i32..dim {
      let Some(above_id) = grid.get(x, y - 1) else {
        bail!("Building row after the first blew up because first row did");
      };
      node_id = *graph
        .get(above_id)
        .unwrap()
        .iter()
        .find(|id| !seen.contains(*id))
        .unwrap();
      grid.insert(x, y, node_id);
      seen.insert(node_id);
    }
  }

  Ok((dim, grid))
}

struct Solver;
impl Day<Parsed, P1Out, P2Out> for Solver {
  fn parse(&self, lines: Vec<String>, _: Option<String>, _: PartId) -> Result<Parsed> {
    let graph = lines_to_graph(&lines);
    graph_to_grid(&graph)
  }

  fn part1(&self, (dim, grid): &Parsed, _: Option<String>) -> Result<P1Out> {
    Ok(*grid.get(dim / 2, dim / 2).unwrap())
  }

  fn part2(&self, (_dim, grid): &Parsed, sample_id: Option<String>) -> Result<P2Out> {
    // This puzzle's part 2 has a sample for which the instructions don't work, so we're doing this live.
    if sample_id.is_some() {
      return Ok("SAMPLE".to_string());
    }

    // These are the ACTUAL coordinates of nodes 1, 2, 3, and 2026
    let [(xp, yp, _), (xq, yq, _), (xr, yr, _), (xs, ys, _)] = [1, 2, 3, 2026].map(|id| {
      grid
        .entries()
        .find(|(_x, _y, inner_id)| **inner_id == id)
        .unwrap()
    });

    // These are the INTENDED coordinates of nodes 1, 2, and 3
    let (xi, yi, xj, yj, xk, yk) = (47, 30, 29, 59, 56, 35);

    // Now vectors from node 1 to the other three, which we'll transform to get node 2026's re-oriented position
    let [(xt, yt), (xu, yu), (xv, yv)] =
      [(xq - xp, yq - yp), (xr - xp, yr - yp), (xs - xp, ys - yp)];

    // Reminder: The cross product of two vectors, a and b, is ax*by - ay*bx.
    // By transforming node 1 and crossing it with the other nodes, we can transform all of their coordinates.
    let t_cross_u = (xt * yu) - (yt * xu);
    let v_cross_u = (xv * yu) - (yv * xu);
    let t_cross_v = (xt * yv) - (yt * xv);

    let cross_x = (xj - xi) * v_cross_u + (xk - xi) * t_cross_v;
    let real_x = xi + cross_x / t_cross_u;

    let cross_y = (yj - yi) * v_cross_u + (yk - yi) * t_cross_v;
    let real_y = yi + cross_y / t_cross_u;

    Ok(format!("{real_x},{real_y}"))
  }
}

fn main() -> Result<()> {
  Solver {}.run(2026, 6)
}
