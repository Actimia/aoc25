use crate::aoc::AdventOfCode;
use anyhow::Result;
use itertools::Itertools;
use std::collections::HashMap;

const INPUT: &str = include_str!("./data/01.txt");

#[derive(Debug, Clone)]
pub struct AoC01 {
  /// ID -> occurrences
  counts: HashMap<u64, usize>,
}

impl AoC01 {
  fn new(input: &str) -> Result<Self> {
    let counts = input.lines().flat_map(|l| l.parse()).counts();
    Ok(Self { counts })
  }
}

impl AdventOfCode for AoC01 {
  const DAY: usize = 1;
  const TITLE: &str = "Dusty Shed";
  type OUTPUT = u64;

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    let most_common_ids = self.counts.into_iter().k_largest_by_key(3, |&(_, c)| c);
    Ok(most_common_ids.map(|(id, _)| id).product())
  }

  fn part_two(self) -> Result<u64> {
    let rarest_ids = self.counts.into_iter().k_smallest_by_key(3, |&(_, c)| c);
    Ok(rarest_ids.map(|(id, _)| id).product())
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
