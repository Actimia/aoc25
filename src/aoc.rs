pub trait AdventOfCode: Clone {
  const DAY: usize;
  const TITLE: &str;
  type OUTPUT: std::fmt::Display;

  fn parse() -> anyhow::Result<Self>;

  fn part_one(self) -> anyhow::Result<Self::OUTPUT>;

  fn part_two(self) -> anyhow::Result<Self::OUTPUT>;
}
