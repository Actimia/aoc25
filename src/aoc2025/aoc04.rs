use crate::{aoc::AdventOfCode, grid::Grid};
use anyhow::bail;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct AoC04 {
  grid: Grid<MapCell>,
}

impl AdventOfCode for AoC04 {
  const DAY: usize = 4;
  const TITLE: &str = "Printing Department";
  const INPUT: &str = include_str!("data/04.txt");
  type OUTPUT = u64;

  fn new(input: &str) -> anyhow::Result<Self> {
    Ok(Self {
      grid: Grid::from_str(input)?,
    })
  }

  fn part_one(self) -> anyhow::Result<u64> {
    // 1376
    Ok(find_accessible(&self.grid).count() as u64)
  }

  fn part_two(self) -> anyhow::Result<u64> {
    // 8587
    fn remove_accessible(grid: Grid<MapCell>) -> (Grid<MapCell>, u64) {
      let mut next = grid.clone();
      let mut removed = 0;
      for (row, col, _) in find_accessible(&grid) {
        next[(row, col)] = MapCell::None;
        removed += 1
      }
      (next, removed)
    }

    let mut total_removed = 0;
    let mut grid = self.grid;
    loop {
      let (next, removed) = remove_accessible(grid);
      total_removed += removed;
      eprintln!("removed {removed} rolls");
      grid = next;
      if removed == 0 {
        break;
      }
    }
    Ok(total_removed)
  }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum MapCell {
  None,
  Roll,
}

impl MapCell {
  fn is_roll(&self) -> bool {
    matches!(self, MapCell::Roll)
  }
}

impl TryFrom<char> for MapCell {
  type Error = anyhow::Error;

  fn try_from(value: char) -> Result<Self, Self::Error> {
    Ok(match value {
      '@' => MapCell::Roll,
      '.' => MapCell::None,
      _ => bail!("Unknown char"),
    })
  }
}

fn find_accessible(grid: &Grid<MapCell>) -> impl Iterator<Item = (usize, usize, &MapCell)> {
  const MAX_NEIGHBORS: usize = 3;

  grid
    .cells()
    .filter(|(_, _, c)| c.is_roll())
    .filter(|(row, col, _)| grid.count_neighbors(*row, *col, MapCell::is_roll) <= MAX_NEIGHBORS)
}

#[cfg(test)]
mod tests {
  use super::*;
  const SAMPLE_INPUT: &str = "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.";

  #[test]
  fn test_part_one() {
    let aoc = AoC04 {
      grid: Grid::from_str(SAMPLE_INPUT).unwrap(),
    };
    let accessible = aoc.part_one().unwrap();
    assert_eq!(accessible, 13);
  }

  #[test]
  fn test_part_two() {
    let aoc = AoC04 {
      grid: Grid::from_str(SAMPLE_INPUT).unwrap(),
    };
    let accessible = aoc.part_two().unwrap();
    assert_eq!(accessible, 43);
  }
}
