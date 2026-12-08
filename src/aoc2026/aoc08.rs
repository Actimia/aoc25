use crate::aoc::AdventOfCode;
use anyhow::Result;

const INPUT: &str = include_str!("./data/08.txt");

#[derive(Debug, Clone)]
pub struct AoC08 {
  seed: Vec<u8>,
  start: usize,
  length: usize,
}

impl AoC08 {
  fn new(input: &str) -> Result<Self> {
    let mut lines = input.lines().flat_map(|l| Some(l.split_once(": ")?.1));

    let seed = lines.next().expect("no seed").as_bytes().to_vec();
    let start = lines.next().expect("no start").parse()?;
    let length = lines.next().expect("no length").parse()?;

    Ok(Self {
      seed,
      start,
      length,
    })
  }

  fn compute_lazy(&self, length: usize) -> Vec<u8> {
    let mut password = self.seed.clone();
    let mut step = 1;

    while password.len() < length {
      // -1 due to 1-indexing
      let next = password[step - 1..step + step - 1].to_vec();
      password.extend(next.iter().rev());
      step += 1;
    }
    password
  }

  fn compute(&mut self, mut offset: usize, triangle_numbers: &[usize]) -> u8 {
    while offset >= self.seed.len() {
      // eprintln!("searching for: {offset}");
      let step = match triangle_numbers.binary_search(&(offset)) {
        Ok(idx) | Err(idx) => idx,
      };

      let prev_tri = triangle_numbers
        .get(step.saturating_sub(1))
        .copied()
        .unwrap_or(0);
      let offset_in_step = offset - prev_tri;
      let offset_in_prev_step = step - offset_in_step; // reverse

      // eprintln!("step: {step}, prev_tri: {prev_tri}, offset_in_step = {offset_in_step}, offset_in_prev_step = {offset_in_prev_step}");

      offset = (step + offset_in_prev_step) - 1;
      // eprintln!("new offset: {offset}")
    }

    self.seed[offset]
  }
}

impl AdventOfCode for AoC08 {
  const DAY: usize = 8;
  const TITLE: &str = "Word Pass";
  type OUTPUT = String;

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<String> {
    let password = self.compute_lazy(self.start + self.length);
    let password = String::from_utf8_lossy(&password[self.start - 1..self.start + self.length - 1]);
    Ok(password.into())
  }

  fn part_two(mut self) -> Result<String> {
    self.start += 100000000000000;

    let triangle_numbers =
      triangle_numbers_up_to(self.length + self.start + 100, self.seed.len() - 1);

    let password: Vec<_> = (self.start..self.start + self.length)
      .map(|offset| self.compute(offset - 1, &triangle_numbers))
      .collect();

    let password = String::from_utf8_lossy(&password);
    Ok(password.into())
  }
}

fn triangle(n: usize) -> usize {
  (n * n + n) / 2
}

fn triangle_numbers_up_to(limit: usize, add: usize) -> Vec<usize> {
  let mut triangle_numbers = vec![];
  let mut prev: usize = 1;
  while prev <= limit {
    prev = triangle(triangle_numbers.len()) + add;
    triangle_numbers.push(prev);
  }
  triangle_numbers
}

#[cfg(test)]
mod test {
  use super::*;

  const SAMPLE_INPUT: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

  #[test]
  fn test_part_one() {
    let problem = AoC08::new(SAMPLE_INPUT).unwrap();
    assert_eq!(problem.part_one().unwrap(), "dceacbed");
  }

  #[test]
  fn test_compute() {
    let mut problem = AoC08::new(SAMPLE_INPUT).unwrap();
    let tris = triangle_numbers_up_to(400, problem.seed.len());
    assert_eq!(problem.compute(22, &tris), b'e');
    assert_eq!(problem.compute(23, &tris), b'b');
    assert_eq!(problem.compute(24, &tris), b'c');
    assert_eq!(problem.compute(25, &tris), b'a');
  }

  #[test]
  fn test_part_two() {
    let problem = AoC08::new(SAMPLE_INPUT).unwrap();
    assert_eq!(problem.part_two().unwrap(), "edebcaac");
  }
}
