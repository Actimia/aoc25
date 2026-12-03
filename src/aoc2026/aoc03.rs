use crate::{aoc::AdventOfCode, grid::Grid};
use anyhow::Result;
use glam::IVec2;
use itertools::Itertools;

const INPUT: &str = include_str!("./data/03.txt");

#[derive(Debug, Clone)]
pub struct AoC03 {
  map: Grid<Tile>,
}

impl AoC03 {
  fn new(input: &str) -> Result<Self> {
    let map = input.parse()?;
    Ok(Self { map })
  }
}

impl AdventOfCode for AoC03 {
  const DAY: usize = 3;
  const TITLE: &str = "Foggy Forest";

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    let mut squares = 0;

    for (row_index, row) in self.map.rows().enumerate() {
      let tree_indices: Vec<_> = row
        .enumerate()
        .filter(|(_, t)| matches!(t, Tile::Tree))
        .map(|(i, _)| i)
        .collect();

      tree_indices
        .into_iter()
        .tuple_combinations()
        .for_each(|(a, b)| {
          let candidate_size = a.abs_diff(b);
          let cand_row = row_index + candidate_size;
          let a1 = self.map.get(a, cand_row);
          let b1 = self.map.get(b, cand_row);
          if let (Some(Tile::Tree), Some(Tile::Tree)) = (a1, b1) {
            squares += 1;
          }
        })
    }

    Ok(squares)
  }

  fn part_two(self) -> Result<u64> {
    let sort_key = |p: &IVec2| (p.x, p.y);

    let bounding_box = self.map.bounding_box();

    let tree_indices: Vec<IVec2> = self
      .map
      .cells()
      .filter(|(_, _, c)| matches!(c, Tile::Tree))
      .map(|(x, y, _)| IVec2::new(x as i32, y as i32))
      .sorted_by_key(sort_key) // any stable order is fine
      .collect();
    let is_tree = |p: &IVec2| {
      bounding_box.contains(p)
        && tree_indices
          .binary_search_by_key(&sort_key(p), sort_key)
          .is_ok()
    };

    // for each potential edge `(a,b)`, create the other corners `(c,d)` and check if they are both trees
    let squares = tree_indices
      .iter()
      .tuple_combinations()
      .filter(|&(&a, &b)| {
        let dir = (b - a).perp();
        if dir.x < 0 {
          // not entirely sure why this works while `dir.y < 0` double counts
          // probably some geometry with `perp`
          return false;
        }
        let (c, d) = (a + dir, b + dir);
        is_tree(&c) && is_tree(&d)
      })
      .count();
    Ok(squares as u64)
  }
}

#[derive(Debug, Clone, Copy)]
enum Tile {
  Empty,
  Tree,
}

impl TryFrom<char> for Tile {
  type Error = anyhow::Error;

  fn try_from(c: char) -> std::prelude::v1::Result<Self, Self::Error> {
    match c {
      '#' => Ok(Self::Tree),
      _ => Ok(Self::Empty),
    }
  }
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_part_one() {
    let problem = AoC03::new("#.#.#\n.....\n#.#.#\n.....\n#.#.#").unwrap();
    std::assert_matches!(problem.part_one(), Ok(5));

    let problem = AoC03::new("#####\n#####\n#####\n#####\n#####").unwrap();
    std::assert_matches!(problem.part_one(), Ok(30));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC03::new("#...#\n.....\n.....\n.....\n#...#").unwrap();
    std::assert_matches!(problem.part_two(), Ok(1));
    let problem = AoC03::new(".#...\n....#\n.....\n#....\n...#.").unwrap();
    std::assert_matches!(problem.part_two(), Ok(1));
    let problem = AoC03::new("..#..\n.....\n#...#\n.....\n..#..").unwrap();
    std::assert_matches!(problem.part_two(), Ok(1));
    let problem =
      AoC03::new("....#..\n.......\n#......\n.......\n......#\n.......\n..#....").unwrap();
    std::assert_matches!(problem.part_two(), Ok(1));

    let problem =
      AoC03::new("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#").unwrap();
    std::assert_matches!(problem.part_two(), Ok(6));

    let problem = AoC03::new("#.###\n.##.#\n##.##\n.#.#.\n.##.#").unwrap();
    std::assert_matches!(problem.part_two(), Ok(5));
  }
}
