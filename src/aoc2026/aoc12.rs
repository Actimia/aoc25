use crate::aoc::AdventOfCode;
use anyhow::Result;

const INPUT: &str = include_str!("./data/12.txt");

#[derive(Debug, Clone)]
pub struct AoC12 {}

impl AoC12 {
  fn new(_input: &str) -> Result<Self> {
    Ok(Self {})
  }
}

impl AdventOfCode for AoC12 {
  const DAY: usize = 12;
  const TITLE: &str = "";
  type OUTPUT = u64;

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    Ok(0)
  }

  fn part_two(self) -> Result<u64> {
    Ok(0)
  }
}

#[cfg(test)]
mod test {
  use super::*;

  const SAMPLE_INPUT: &str = "";

  #[test]
  fn test_part_one() {
    let problem = AoC12::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_one(), Ok(0));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC12::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(0));
  }
}
