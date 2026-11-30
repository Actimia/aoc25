pub trait AdventOfCode: Clone {
  const DAY: usize;
  const TITLE: &str;

  fn parse() -> anyhow::Result<Self>;

  fn part_one(self) -> anyhow::Result<u64>;

  fn part_two(self) -> anyhow::Result<u64>;
}
