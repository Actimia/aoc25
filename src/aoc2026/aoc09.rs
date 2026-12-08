use crate::aoc::AdventOfCode;
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct AoC09 {}

impl AoC09 {}

impl AdventOfCode for AoC09 {
  const DAY: usize = 9;
  const TITLE: &str = "";
  const INPUT: &str = include_str!("./data/09.txt");
  type OUTPUT = u64;

  fn new(_input: &str) -> Result<Self> {
    Ok(Self {})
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
    let problem = AoC09::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_one(), Ok(0));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC09::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(0));
  }
}
