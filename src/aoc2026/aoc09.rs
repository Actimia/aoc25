use std::fmt::Display;

use crate::{aoc::AdventOfCode, grid::Grid, unionfind::UnionFind};
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct AoC09 {
  circuit: Grid<Tile>,
  circuit2: Grid<(Tile, usize)>,
  unions: UnionFind<(usize, usize)>,
}

impl AoC09 {
  fn cost(&self) -> u64 {
    self
      .circuit
      .cells()
      .map(|(x, y, t)| (1000 * (x as u64) + (y as u64) + 1) * t.cost())
      .sum()
  }

  fn pick_component(&self, x: usize, y: usize) -> Option<Tile> {
    self
      .circuit
      .get(x, y)
      .filter(|t| matches!(t, Tile::Empty))?;

    let adj = self.circuit.adjacent(x, y);

    let (up_in, up_poss) = adj
      .up
      .map(|t| t.connections(Direction::Down))
      .unwrap_or_default();

    let (down_in, down_poss) = adj
      .down
      .map(|t| t.connections(Direction::Up))
      .unwrap_or_default();

    let (left_in, left_poss) = adj
      .left
      .map(|t| t.connections(Direction::Right))
      .unwrap_or_default();
    let (right_in, right_poss) = adj
      .right
      .map(|t| t.connections(Direction::Left))
      .unwrap_or_default();

    Tile::from_connections(up_in, left_in, right_in, down_in)
      .or_else(|| Tile::from_connections(up_poss, left_poss, right_poss, down_poss))
  }

  fn pick_component_two(&self, x: usize, y: usize) -> Option<(Tile, usize)> {
    let &(_, ufi) = self
      .circuit2
      .get(x, y)
      .filter(|(t, _)| matches!(t, Tile::Empty))?;

    let adj = self.circuit2.adjacent(x, y);

    let (up_in, up_poss) = adj
      .up
      .map(|(t, _)| t.connections(Direction::Down))
      .unwrap_or_default();

    let (down_in, down_poss) = adj
      .down
      .map(|(t, _)| t.connections(Direction::Up))
      .unwrap_or_default();

    let (left_in, left_poss) = adj
      .left
      .map(|(t, _)| t.connections(Direction::Right))
      .unwrap_or_default();

    let (right_in, right_poss) = adj
      .right
      .map(|(t, _)| t.connections(Direction::Left))
      .unwrap_or_default();

    Tile::from_connections(up_in, left_in, right_in, down_in)
      .or_else(|| Tile::from_connections(up_poss, left_poss, right_poss, down_poss))
      .map(|t| (t, ufi))
  }
}

impl AdventOfCode for AoC09 {
  const DAY: usize = 9;
  const TITLE: &str = "Peaceful Parlor";
  const INPUT: &str = include_str!("./data/09.txt");
  type OUTPUT = u64;

  fn new(input: &str) -> Result<Self> {
    let circuit: Grid<Tile> = input.parse()?;

    let mut ufi = 0;
    let circuit2 = circuit.clone().map(|t| match t {
      Tile::Obstruction => (t, 0),
      t => (t, {
        ufi += 1;
        ufi
      }),
    });

    let unions = UnionFind::new(circuit2.cells().map(|(x, y, _)| (x, y)));

    Ok(Self {
      circuit,
      circuit2,
      unions,
    })
  }

  fn part_one(mut self) -> Result<u64> {
    loop {
      let mut added = false;

      for x in 0..self.circuit.width() {
        for y in 0..self.circuit.height() {
          if let Some(component) = self.pick_component(x, y) {
            self.circuit.set(x, y, component);
            added = true;
          }
        }
      }

      if !added {
        break;
      }
    }
    Ok(self.cost())
  }

  fn part_two(mut self) -> Result<u64> {
    loop {
      for x in 0..self.circuit.width() {
        for y in 0..self.circuit.height() {
          if let Some((component, ufi)) = self.pick_component_two(x, y) {
            self.circuit2.set(x, y, (component, ufi));
          }
        }
      }

      if self.unions.sets() == 1 {
        break;
      }
    }
    Ok(self.cost())
  }
}

enum Direction {
  Up,
  Left,
  Right,
  Down,
}

#[derive(Debug, Clone, Copy)]
enum Tile {
  Empty,
  Obstruction,
  UpDown,
  LeftRight,
  DownRight,
  DownLeft,
  UpRight,
  UpLeft,
}

impl Tile {
  /// (connects_to, can_connect)
  fn connections(&self, dir: Direction) -> (u32, u32) {
    use Direction as D;
    match (self, dir) {
      (Self::Empty, _) => (0, 1),
      (Self::UpDown, D::Up | D::Down) => (1, 1),
      (Self::LeftRight, D::Left | D::Right) => (1, 1),
      (Self::DownRight, D::Right | D::Down) => (1, 1),
      (Self::DownLeft, D::Left | D::Down) => (1, 1),
      (Self::UpLeft, D::Up | D::Left) => (1, 1),
      (Self::UpRight, D::Up | D::Right) => (1, 1),
      _ => (0, 0),
    }
  }

  fn from_connections(up: u32, left: u32, right: u32, down: u32) -> Option<Self> {
    match (up, left, right, down) {
      (1, 1, 0, 0) => Some(Self::UpLeft),
      (1, 0, 1, 0) => Some(Self::UpRight),
      (1, 0, 0, 1) => Some(Self::UpDown),
      (0, 1, 1, 0) => Some(Self::LeftRight),
      (0, 1, 0, 1) => Some(Self::DownLeft),
      (0, 0, 1, 1) => Some(Self::DownRight),
      _ => None,
    }
  }

  fn cost(&self) -> u64 {
    match self {
      Tile::Empty => 0,
      Tile::Obstruction => 0,
      Tile::UpDown => 2,
      Tile::LeftRight => 3,
      Tile::DownRight => 5,
      Tile::DownLeft => 7,
      Tile::UpRight => 11,
      Tile::UpLeft => 13,
    }
  }
}

impl Display for Tile {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Tile::Empty => write!(f, "."),
      Tile::Obstruction => write!(f, "#"),
      Tile::UpDown => write!(f, "|"),
      Tile::LeftRight => write!(f, "-"),
      Tile::DownRight => write!(f, "F"),
      Tile::DownLeft => write!(f, "7"),
      Tile::UpLeft => write!(f, "J"),
      Tile::UpRight => write!(f, "L"),
    }
  }
}

impl TryFrom<char> for Tile {
  type Error = anyhow::Error;

  fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
    Ok(match value {
      '.' => Self::Empty,
      '#' => Self::Obstruction,
      'L' => Self::UpRight,
      'J' => Self::UpLeft,
      'F' => Self::DownRight,
      '7' => Self::DownLeft,
      '|' => Self::UpDown,
      '-' => Self::LeftRight,
      _ => anyhow::bail!("unparsable tile: {value}"),
    })
  }
}

#[cfg(test)]
mod test {
  use super::*;

  const SAMPLE_INPUT: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..";

  #[test]
  fn test_pick_component() {
    let problem = AoC09::new(SAMPLE_INPUT).unwrap();
    eprintln!("{}", problem.circuit);
    // std::assert_matches!(problem.pick_component(0, 0), Some(Tile::DownRight));
    std::assert_matches!(problem.pick_component(2, 0), Some(Tile::DownLeft));
  }

  #[test]
  fn test_cost() {
    let problem = AoC09::new("F-7\n|#|\nL-J").unwrap();
    assert_eq!(problem.cost(), 50104)
  }

  #[test]
  fn test_part_one() {
    let problem = AoC09::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_one(), Ok(290521));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC09::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(0));
  }
}
