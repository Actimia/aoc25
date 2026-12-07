use std::collections::HashMap;

use crate::aoc::AdventOfCode;
use anyhow::{Result, bail};
use glam::IVec2;
use z3::{Solver, ast::Int};

const INPUT: &str = include_str!("./data/07.txt");

#[derive(Debug, Clone)]
pub struct AoC07 {
  instructions: Instructions,
}

impl AoC07 {
  fn new(input: &str) -> Result<Self> {
    let instructions = input.lines().flat_map(Location::parse).collect();
    Ok(Self {
      instructions: Instructions(instructions),
    })
  }
}

impl AdventOfCode for AoC07 {
  const DAY: usize = 7;
  const TITLE: &str = "Lava Flows";

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<u64> {
    let shovel = self.instructions.resolve("SHOVEL")?;
    eprintln!("Shovel is at: {},{}", shovel.x, shovel.y);
    Ok(0)
  }

  fn part_two(self) -> Result<u64> {
    let solver = Solver::new();

    let mut consts: HashMap<_, _> = self
      .instructions
      .0
      .iter()
      .map(|(id, _)| {
        let x = Int::new_const(format!("{id}_x"));
        let y = Int::new_const(format!("{id}_y"));
        (id.clone(), (x, y))
      })
      .collect();

    let mut get_consts = |id: &str| -> (Int, Int) {
      consts
        .entry(id.into())
        .or_insert_with(|| {
          let x = Int::new_const(format!("{id}_x"));
          let y = Int::new_const(format!("{id}_y"));
          (x, y)
        })
        .clone()
    };

    for (id, inst) in self.instructions.0 {
      let (x, y) = get_consts(&id);

      match inst {
        Location::Exact(at) => {
          solver.assert(x.eq(at.x));
          solver.assert(y.eq(at.y));
        }
        Location::Relative(offset, from) => {
          let (from_x, from_y) = get_consts(&from);
          solver.assert((from_x + offset.x).eq(x));
          solver.assert((from_y + offset.y).eq(y));
        }
        Location::Between(a, b) => {
          let (a_x, a_y) = get_consts(&a);
          let (b_x, b_y) = get_consts(&b);

          solver.assert((y * 2).eq(a_x + b_x));
          solver.assert((x * 2).eq(a_y + b_y));
        }
      }
    }

    let (xx, xy) = get_consts("SHOVEL");
    for solution in solver.solutions([xx, xy], false).take(15) {
      let mut sol = solution.iter().map(|x| x.as_i64().unwrap());
      let x_x = sol.next().unwrap();
      let x_y = sol.next().unwrap();

      eprintln!("X is at: {},{}", x_x, x_y);
    }

    // let x = self.instructions.resolve("X")?;
    // eprintln!("Shovel is at: {},{}", x.x, x.y);
    Ok(0)
  }
}

#[derive(Debug, Clone)]
struct Instructions(HashMap<String, Location>);

impl Instructions {
  fn resolve(&self, id: &str) -> Result<IVec2> {
    match self.0.get(id) {
      Some(Location::Exact(l)) => Ok(*l),
      Some(Location::Relative(offset, from)) => Ok(offset + self.resolve(&from)?),
      Some(Location::Between(a, b)) => Ok((self.resolve(&a)? + self.resolve(&b)?) / 2),
      None => bail!("Missing id: {id}"),
    }
  }
}

#[derive(Debug, Clone)]
enum Location {
  Exact(IVec2),
  Relative(IVec2, String),
  Between(String, String),
}

impl Location {
  fn parse(line: &str) -> Option<(String, Location)> {
    fn ivec(input: &str) -> Option<IVec2> {
      let (x, y) = input.trim().split_once(",")?;
      Some(IVec2::new(x.parse().ok()?, y.parse().ok()?))
    }

    let (id, rest) = line.split_once(" is ")?;

    let location = match rest {
      exact if exact.starts_with("at ") => {
        let pos = ivec(exact.strip_prefix("at ")?)?;
        Self::Exact(pos)
      }
      between if between.starts_with("between ") => {
        let (a, b) = between.strip_prefix("between ")?.split_once(" and ")?;
        Self::Between(a.trim().to_string(), b.trim().to_string())
      }
      rel if rel.contains(" from ") => {
        let (offset, from) = rel.split_once(" from ")?;

        Self::Relative(ivec(offset)?, from.trim().to_string())
      }
      _ => return None,
    };
    Some((id.trim().to_string(), location))
  }
}

#[cfg(test)]
mod test {
  use super::*;

  const SAMPLE_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

  #[test]
  fn test_part_one() {
    let problem = AoC07::new(SAMPLE_INPUT).unwrap();
    assert_eq!(
      problem.instructions.resolve("SHOVEL").unwrap(),
      IVec2::new(10185, 13797)
    );
  }

  #[test]
  fn test_part_two() {
    let problem = AoC07::new(SAMPLE_INPUT).unwrap();
    std::assert_matches!(problem.part_two(), Ok(0));
  }
}
