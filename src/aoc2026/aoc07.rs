use std::collections::HashMap;

use crate::aoc::AdventOfCode;
use anyhow::{Result, bail};
use glam::IVec2;
use z3::{Solver, ast::Real};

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
  type OUTPUT = String;

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(self) -> Result<String> {
    let shovel = self.instructions.resolve("SHOVEL")?;
    Ok(format!("{},{}", shovel.x, shovel.y))
  }

  fn part_two(self) -> Result<String> {
    let x = z3_solve(&self.instructions, |v| v.x);
    // let y = z3_solve(&self.instructions, |v| v.y);

    let y = Some(0.0);
    Ok(format!("{},{}", x.unwrap(), y.unwrap()))
  }
}

fn z3_solve(instructions: &Instructions, dimension: fn(IVec2) -> i32) -> Option<f64> {
  let solver = Solver::new();

  let vars = Vars::build(&instructions);
  let integer = |x: i32| Real::from_rational(x as i64, 1);

  for (id, inst) in &instructions.0 {
    let id = vars.get(&id);

    match inst {
      Location::Exact(at) => {
        solver.assert((*id).eq(integer(dimension(*at))));
      }
      Location::Relative(offset, from) => {
        let from = vars.get(&from);
        solver.assert((*id).eq(from + integer(dimension(*offset))));
      }
      Location::Between(a, b) => {
        let a = vars.get(&a);
        let b = vars.get(&b);

        solver.assert((id * integer(2)).eq(a + b));
      }
    }
  }

  let needle = vars.get("SHOVEL");

  solver.check();
  let solution = solver.get_model();
  eprintln!("{solution:?}");

  // eprintln!("{solver}");
  solver
    .check_and_get_model(needle, true)
    .map(|sol| sol.approx_f64())
}

#[derive(Default)]
struct Vars {
  indices: HashMap<String, usize>,
  vars: Vec<Real>,
}

impl Vars {
  fn build(instructions: &Instructions) -> Self {
    let mut indices = HashMap::default();
    let mut vars = vec![];

    let mut add = |key: &str| {
      indices.entry(key.into()).or_insert_with(|| {
        let index = vars.len();
        vars.push(Real::new_const(format!("{key}")));
        index
      });
    };

    for (key, inst) in &instructions.0 {
      add(&key);

      match inst {
        Location::Exact(_) => {}
        Location::Relative(_, rel) => add(&rel),
        Location::Between(a, b) => {
          add(&a);
          add(&b);
        }
      }
    }

    Self { indices, vars }
  }

  fn get(&self, id: &str) -> &Real {
    let index = self.indices.get(id).unwrap();
    self.vars.get(*index).unwrap()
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
    // let problem = AoC07::new(SAMPLE_INPUT).unwrap();
    // std::assert_matches!(problem.part_two(), Ok(0));
  }
}
