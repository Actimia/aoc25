use crate::aoc::AdventOfCode;
use anyhow::Result;
use itertools::Itertools;

const INPUT: &str = include_str!("./data/01.txt");

#[derive(Debug, Clone)]
pub struct AoC01 {
  ids: Vec<u64>,
}

impl AoC01 {
  fn new(input: &str) -> Result<Self> {
    let ids = input.lines().flat_map(|l| l.parse()).collect();
    Ok(Self { ids })
  }
}

impl AdventOfCode for AoC01 {
  const DAY: usize = 1;
  const TITLE: &str = "Dusty Shed";

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    let counts = self.ids.into_iter().counts();
    let counts = counts.into_iter().sorted_by_key(|&(_, c)| c);
    Ok(counts.rev().take(3).map(|(v, _)| v).product())
  }

  fn part_two(self) -> Result<u64> {
    let counts = self.ids.into_iter().counts();
    let counts = counts.into_iter().sorted_by_key(|&(_, c)| c);
    Ok(counts.take(3).map(|(v, _)| v).product())
  }
}

#[cfg(test)]
mod test {
  use super::*;

  const SAMPLE_INPUT: &str =
    "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

  #[test]
  fn test_part_one() {
    let problem = AoC01::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_one(), Ok(186276));
  }

  #[test]
  fn test_part_two() {
    let problem = AoC01::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(193050));
  }
}
