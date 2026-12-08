use crate::{aoc::AdventOfCode, exts::iterator::IteratorExt};
use std::ops::RangeInclusive;

const INPUT: &str = include_str!("data/05.txt");

#[derive(Clone, Eq, PartialEq)]
pub struct AoC05 {
  fresh: Vec<RangeInclusive<u64>>,
  ids: Vec<u64>,
}

impl AdventOfCode for AoC05 {
  const DAY: usize = 5;
  const TITLE: &str = "Cafeteria";
  type OUTPUT = u64;

  fn parse() -> anyhow::Result<Self> {
    INPUT.try_into()
  }

  fn part_one(self) -> anyhow::Result<u64> {
    let AoC05 { ids, fresh } = self;
    let count = ids
      .iter()
      .filter(|id| fresh.iter().any(|r| r.contains(id)))
      .count();
    Ok(count as u64)
  }

  fn part_two(self) -> anyhow::Result<u64> {
    // 338348170606125: too high
    // 332998283036769

    let mut ranges = self.fresh;
    loop {
      let (new, count) = merge_ranges(ranges);
      ranges = new;
      if count == 0 {
        break;
      }
    }

    let sum: usize = ranges.into_iter().map(|r| r.count()).sum();
    Ok(sum as u64)
  }
}

impl TryFrom<&str> for AoC05 {
  type Error = anyhow::Error;

  fn try_from(value: &str) -> Result<Self, Self::Error> {
    let (ranges, ids) = value
      .split_once("\n\n")
      .ok_or(anyhow::anyhow!("part missing"))?;

    let fresh_ranges = ranges
      .lines()
      .map(|l| -> anyhow::Result<RangeInclusive<u64>> {
        let (lo, hi) = l.split_once("-").ok_or(anyhow::anyhow!("range missing"))?;
        Ok((lo.parse()?)..=(hi.parse()?))
      })
      .flatten_verbose()
      .collect();

    let ids = ids
      .lines()
      .map(|l| l.parse::<u64>())
      .flatten_verbose()
      .collect();

    Ok(AoC05 {
      fresh: fresh_ranges,
      ids,
    })
  }
}

fn merge_ranges(ranges: Vec<RangeInclusive<u64>>) -> (Vec<RangeInclusive<u64>>, usize) {
  #[inline]
  fn overlaps(a: &RangeInclusive<u64>, b: &RangeInclusive<u64>) -> bool {
    a.start() <= b.end() && b.start() <= a.end()
  }

  let mut new = vec![];
  let mut count = 0;
  for range in ranges.into_iter() {
    if let Some(overlap) = new.iter_mut().find(|r| overlaps(r, &range)) {
      *overlap = (*overlap.start().min(range.start()))..=(*overlap.end().max(range.end()));
      count += 1;
    } else {
      new.push(range);
    }
  }
  (new, count)
}

#[cfg(test)]
mod tests {
  use super::*;

  const SAMPLE_INPUT: &str = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32";

  #[test]
  fn test_one() {
    let inventory: AoC05 = SAMPLE_INPUT.try_into().unwrap();
    let fresh = inventory.part_one().unwrap();
    assert_eq!(fresh, 3);
  }

  #[test]
  fn test_two() {
    let inventory: AoC05 = SAMPLE_INPUT.try_into().unwrap();
    let fresh = inventory.part_two().unwrap();
    assert_eq!(fresh, 14);
  }
}
