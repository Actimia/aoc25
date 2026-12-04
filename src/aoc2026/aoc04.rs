use crate::aoc::AdventOfCode;
use anyhow::Result;

const INPUT: &str = include_str!("./data/04.txt");

#[derive(Debug, Clone)]
pub struct AoC04 {
  problems: Vec<Problem>,
}

impl AoC04 {
  fn new(input: &str) -> Result<Self> {
    let problems = input.lines().map(Problem::new).collect();
    Ok(Self { problems })
  }
}

impl AdventOfCode for AoC04 {
  const DAY: usize = 4;
  const TITLE: &str = "Perilous Pier";

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    let min = self.problems.iter().map(Problem::solve).sum();
    Ok(min)
  }

  fn part_two(self) -> Result<u64> {
    let barcode = self.problems.into_iter().flat_map(|p| p.barcode).collect();
    Ok(Problem { barcode }.solve())
  }
}

#[derive(Debug, Clone)]
struct Problem {
  barcode: Vec<char>,
}

impl Problem {
  fn new(input: &str) -> Self {
    Self {
      barcode: input.chars().collect(),
    }
  }

  fn solve(&self) -> u64 {
    for len in 1..self.barcode.len() {
      let mut chunks = self.barcode.chunks(len);
      let mut pattern = chunks.next().unwrap().to_vec();

      let matches = chunks.all(|chunk| {
        pattern.iter_mut().zip(chunk).all(|(a, &b)| {
          match (*a, b) {
            (_, '?') => {}
            ('?', b) => *a = b,
            (a, b) if a != b => return false,
            _ => {}
          };
          true
        })
      });

      if matches {
        return len as u64;
      }
    }
    // we do not check the "full" pattern, which always passes
    self.barcode.len() as u64
  }
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_part_one() {
    assert_eq!(Problem::new("o??v???y").solve(), 5);
    assert_eq!(Problem::new("??b?????").solve(), 1);
    assert_eq!(Problem::new("??bg?v??").solve(), 4);
    assert_eq!(Problem::new("????").solve(), 1);
    assert_eq!(Problem::new("y??vo").solve(), 5);
  }

  #[test]
  fn test_part_two() {
    let problem =
      Problem::new("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");
    std::assert_matches!(problem.solve(), 16);
  }
}
