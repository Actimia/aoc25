use crate::aoc::AdventOfCode;
use anyhow::Result;
use itertools::Itertools;
use std::{cmp::Reverse, iter::once};

#[derive(Debug, Clone)]
pub struct AoC02 {
  program: Vec<Waypoint>,
}

impl AoC02 {
  fn new(input: &str) -> Result<Self> {
    let program = input.chars().flat_map(Waypoint::new).collect();
    Ok(Self { program })
  }
}

impl AdventOfCode for AoC02 {
  const DAY: usize = 2;
  const TITLE: &str = "Fulminating Farmland";
  type OUTPUT = u64;

  fn parse() -> Result<Self> {
    Self::new(include_str!("./data/02.txt"))
  }

  fn part_one(self) -> Result<u64> {
    let waypoints = once(Waypoint::R).chain(self.program);
    let distance = waypoints
      .tuple_windows()
      .map(|(a, b)| a.distance_between(b) as u64)
      .sum();
    Ok(distance)
  }

  fn part_two(mut self) -> Result<u64> {
    self.program.sort_by_key(|&w| Reverse(w));
    self.part_one()
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
enum Waypoint {
  R = 6,
  O = 1,
  Y = 2,
  G = 3,
  B = 4,
  V = 5,
}

impl Waypoint {
  fn new(c: char) -> Option<Waypoint> {
    match c {
      'r' => Some(Self::R),
      'o' => Some(Self::O),
      'y' => Some(Self::Y),
      'g' => Some(Self::G),
      'b' => Some(Self::B),
      'v' => Some(Self::V),
      _ => None,
    }
  }

  fn distance_between(self, next: Waypoint) -> u32 {
    if self == next {
      return 6;
    }
    let dist = (next as i32) - (self as i32);
    ((dist + 6) % 6) as u32
  }
}

#[cfg(test)]
mod test {
  use super::*;

  // const SAMPLE_INPUT: &str = "obbvb";

  #[test]
  fn test_part_one() {
    let problem = AoC02::new("obbvb").unwrap();
    std::assert_matches!(problem.part_one(), Ok(16));
    let problem = AoC02::new("roygbv").unwrap();
    std::assert_matches!(problem.part_one(), Ok(11));
    let problem = AoC02::new("vbgyor").unwrap();
    std::assert_matches!(problem.part_one(), Ok(30));
    let problem = AoC02::new("vvvvvv").unwrap();
    std::assert_matches!(problem.part_one(), Ok(35));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC02::new("rybryb").unwrap();
    std::assert_matches!(problem.part_two(), Ok(32));
    let problem = AoC02::new("vrvbvg").unwrap();
    std::assert_matches!(problem.part_two(), Ok(33));
    let problem = AoC02::new("groovyyoyo").unwrap();
    std::assert_matches!(problem.part_two(), Ok(55));
    let problem = AoC02::new("roygbvroygbvroygbv").unwrap();
    std::assert_matches!(problem.part_two(), Ok(103));
  }
}
