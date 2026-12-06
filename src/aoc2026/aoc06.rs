use std::collections::{HashMap, HashSet};

use crate::{aoc::AdventOfCode, grid::Grid};
use anyhow::{Context, Result, ensure};
use glam::IVec2;

const INPUT: &str = include_str!("./data/06.txt");

#[derive(Debug, Clone)]
pub struct AoC06 {
  lights: Lights,
}

impl AoC06 {
  fn new(input: &str) -> Result<Self> {
    let mut lights = Lights::new();

    for line in input.lines() {
      if let Some((src, dsts)) = line.split_once('-') {
        let src = src.parse()?;
        for dst in dsts.split(',') {
          let dst = dst.parse()?;

          lights.insert(src, dst);
        }
      }
    }

    Ok(Self { lights })
  }
}

impl AdventOfCode for AoC06 {
  const DAY: usize = 6;
  const TITLE: &str = "Obscured Airfield";

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    let grid = self.lights.resolve_positions()?;
    let side_length = grid.height();
    let result = grid.get(side_length / 2, side_length / 2).unwrap().unwrap();
    Ok(result as u64)
  }

  fn part_two(self) -> Result<u64> {
    let grid = self.lights.resolve_positions()?;

    for grid in rotations(grid) {
      let ps = find_special(&grid)?;
      if let Some(p2026) = check_special(ps) {
        eprintln!("Solution: {},{}", p2026.x, p2026.y);
        return Ok(0);
      }
    }

    Ok(0)
  }
}

// is this doable in a lazy way?
fn rotations<T: Clone>(grid: Grid<T>) -> Vec<Grid<T>> {
  let mut res = vec![];

  res.push(grid.clone());
  let r1 = grid.rotate();
  let r2 = r1.rotate();
  let r3 = r2.rotate();
  res.push(r1);
  res.push(r2);
  res.push(r3);

  let f = grid.flip();
  let fr1 = f.rotate();
  let fr2 = fr1.rotate();
  let fr3 = fr2.rotate();
  res.push(f);
  res.push(fr1);
  res.push(fr2);
  res.push(fr3);

  let t = grid.transpose();
  let tr1 = t.rotate();
  let tr2 = tr1.rotate();
  let tr3 = tr2.rotate();
  res.push(t);
  res.push(tr1);
  res.push(tr2);
  res.push(tr3);

  res
}

fn check_special(positions: (IVec2, IVec2, IVec2, IVec2)) -> Option<IVec2> {
  const P1: IVec2 = IVec2::new(47, 30);
  const P2: IVec2 = IVec2::new(29, 59);
  const P3: IVec2 = IVec2::new(56, 35);

  let (p1, p2, p3, p2026) = positions;
  let offset_p1 = P1 - p1;
  let p2 = p2 + offset_p1;
  let p3 = p3 + offset_p1;

  if p2 == P2 && p3 == P3 {
    let p2026 = p2026 + offset_p1;
    Some(p2026)
  } else {
    None
  }
}

fn find_special(grid: &Grid<Option<u32>>) -> Result<(IVec2, IVec2, IVec2, IVec2)> {
  let mut id1 = None;
  let mut id2 = None;
  let mut id3 = None;
  let mut id2026 = None;

  for (x, y, val) in grid.cells() {
    match val {
      Some(1) => id1 = Some(IVec2::new(x as i32, y as i32)),
      Some(2) => id2 = Some(IVec2::new(x as i32, y as i32)),
      Some(3) => id3 = Some(IVec2::new(x as i32, y as i32)),
      Some(2026) => id2026 = Some(IVec2::new(x as i32, y as i32)),
      _ => {}
    }
  }

  Ok((
    id1.context("did not find id 1")?,
    id2.context("did not find id 2")?,
    id3.context("did not find id 3")?,
    id2026.context("did not find id 2026")?,
  ))
}

#[derive(Debug, Clone)]
struct Lights(HashMap<u32, Vec<u32>>);

impl Lights {
  fn new() -> Self {
    Self(HashMap::new())
  }

  fn resolve_positions(&self) -> Result<Grid<Option<u32>>> {
    let num_lights = self.0.len();
    let side_length = num_lights.isqrt();

    ensure!(side_length * side_length == num_lights, "not a square");
    let (&corner, connections) = self
      .0
      .iter()
      .find(|(_, x)| x.len() == 2)
      .context("no corner found")?;

    let mut placed: HashSet<u32> = HashSet::new();

    let mut conns = connections.iter();
    let mut grid: Grid<Option<u32>> = Grid::new(side_length, side_length, None);
    grid.set(0, 0, Some(corner));
    placed.insert(corner);

    let top = *conns.next().context("no top")?;
    grid.set(0, 1, Some(top));
    placed.insert(top);

    let left = *conns.next().context("no left")?;
    grid.set(1, 0, Some(left));
    placed.insert(left);

    // TODO: resolve just the edges
    // walk grid in diagonal bands
    for band in 2..side_length {
      for x in 0..=band {
        let y = band - x;

        let above = if y == 0 {
          None
        } else {
          grid.get(x, y - 1).and_then(Option::as_ref).copied()
        };
        let left = if x == 0 {
          None
        } else {
          grid.get(x - 1, y).and_then(Option::as_ref).copied()
        };

        let here = self
          .find(above, left, &placed)
          .context("could not resolve")?;

        grid.set(x, y, Some(here));
        placed.insert(here);
      }
    }

    for x in 0..side_length {
      for y in 0..side_length {
        if grid.get(x, y).expect("in bounds").is_some() {
          continue;
        }

        let above = if y == 0 {
          None
        } else {
          grid.get(x, y - 1).and_then(Option::as_ref).copied()
        };
        let left = if x == 0 {
          None
        } else {
          grid.get(x - 1, y).and_then(Option::as_ref).copied()
        };

        let here = self
          .find(above, left, &placed)
          .context("could not resolve")?;

        grid.set(x, y, Some(here));
        placed.insert(here);
      }
    }

    Ok(grid)
  }

  fn insert(&mut self, light1: u32, light2: u32) {
    self.0.entry(light1).or_default().push(light2);
    self.0.entry(light2).or_default().push(light1);
  }

  fn neighbors(&self, light: u32) -> Option<&[u32]> {
    self.0.get(&light).map(Vec::as_slice)
  }

  fn find(&self, above: Option<u32>, left: Option<u32>, placed: &HashSet<u32>) -> Option<u32> {
    match (above, left) {
      (Some(a), Some(l)) => {
        let above = self.0.get(&a)?;
        let left = self.0.get(&l)?;
        above
          .iter()
          .filter(|l| !placed.contains(l))
          .find(|l| left.contains(l))
          .copied()
      }
      (Some(prev), None) | (None, Some(prev)) => {
        // along an edge, find candidate with fewest neighbors of its own
        let neighbors = self.neighbors(prev)?;

        let (least_connected, _) = neighbors
          .iter()
          .filter(|&l| !placed.contains(l))
          .map(|&l| (l, self.neighbors(l).unwrap()))
          .min_by_key(|(_, ns)| ns.len())?;

        Some(least_connected)
      }
      _ => None,
    }
  }
}

#[cfg(test)]
mod test {
  use super::*;

  const SAMPLE_INPUT: &str = "";

  #[test]
  fn test_part_one() {
    let problem = AoC06::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_one(), Ok(0));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC06::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(0));
  }
}
