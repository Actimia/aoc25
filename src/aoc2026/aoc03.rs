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

    let size = IVec2::new(self.map.width() as i32, self.map.height() as i32);
    let in_grid = |p: &IVec2| (0..size.x).contains(&p.x) && (0..size.y).contains(&p.y);

    let mut squares = 0;
    let tree_indices: Vec<IVec2> = self
      .map
      .cells()
      .filter(|(_, _, c)| matches!(c, Tile::Tree))
      .map(|(x, y, _)| IVec2::new(x as i32, y as i32))
      .sorted_by_key(sort_key) // any stable order is fine
      .collect();
    let is_tree = |p: &IVec2| {
      in_grid(p)
        && tree_indices
          .binary_search_by_key(&sort_key(p), sort_key)
          .is_ok()
    };

    tree_indices
      .iter()
      .tuple_combinations()
      .for_each(|(&a, &b)| {
        let dir = (b - a).perp();
        if dir.x < 0 {
          // not entirely sure why this works while `dir.y < 0` double counts
          // probably some geometry around `perp`
          return;
        }
        let (c, d) = (a + dir, b + dir);
        if is_tree(&c) && is_tree(&d) {
          squares += 1;
        }
      });
    Ok(squares)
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
