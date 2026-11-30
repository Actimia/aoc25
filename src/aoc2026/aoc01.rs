use crate::aoc::AdventOfCode;
use anyhow::Result;

const INPUT: &str = include_str!("./data/01.txt");

#[derive(Debug, Clone)]
pub struct AoC01 {}

impl AoC01 {
  fn new(_input: &str) -> Result<Self> {
    Ok(Self {})
  }
}

impl AdventOfCode for AoC01 {
  const DAY: usize = 1;
  const TITLE: &str = "";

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
    let problem = AoC01::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_one(), Ok(0));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC01::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(0));
  }
}
