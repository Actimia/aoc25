use std::{
  collections::{HashSet, VecDeque},
  fmt::Display,
  str::FromStr,
};

use crate::aoc::AdventOfCode;
use anyhow::Result;

const INPUT: &str = include_str!("./data/05.txt");

#[derive(Debug, Clone)]
pub struct AoC05 {
  buttons: Vec<Button>,
}

impl AoC05 {
  fn new(input: &str) -> Result<Self> {
    let buttons: Vec<Button> = input
      .split(' ')
      .map(|s| Button::from_str(s).unwrap())
      .collect();
    print_buttons("buttons: ", &buttons);
    Ok(Self { buttons })
  }
}

impl AdventOfCode for AoC05 {
  const DAY: usize = 5;
  const TITLE: &str = "Rhythmic Factory";

  fn parse() -> Result<Self> {
    Self::new(INPUT)
  }

  fn part_one(mut self) -> Result<u64> {
    self.buttons.push(Button::Null);
    let mut seen = HashSet::new();

    for &b1 in &self.buttons {
      for &b2 in &self.buttons {
        for &b3 in &self.buttons {
          let program = &[b1, b2, b3];
          seen.insert(execute(program));
        }
      }
    }

    Ok(seen.into_iter().map(|o| o as u64).sum())
  }

  fn part_two(self) -> Result<u64> {
    let mut queue: VecDeque<(Button, u32)> = VecDeque::new();
    let mut seen: HashSet<u32> = HashSet::new();

    for &b in &self.buttons {
      queue.push_back((b, 0));
    }

    while let Some((btn, state)) = queue.pop_front() {
      if let Some(new_state) = btn.execute(state) {
        if seen.contains(&new_state) {
          // has already been visited
          continue;
        } else {
          seen.insert(new_state);
          for &b in &self.buttons {
            queue.push_back((b, new_state))
          }
        }
      }
    }

    Ok(seen.into_iter().map(|o| o as u64).sum())
  }
}

#[derive(Clone, Copy, Debug)]
enum Button {
  Null,
  PushDigit(u32),
  Multiply(u32),
  Divide(u32),
  ReplaceDigit(u32, u32),
  Octal,
  Backspace,
}

impl Button {
  fn execute(self, state: u32) -> Option<u32> {
    match self {
      Self::Null => Some(state),
      Self::PushDigit(n) => Some(state * 10 + n),
      Self::Multiply(rhs) => Some(state * rhs),
      Self::Divide(den) => Some(state / den),
      Self::ReplaceDigit(replace, with) => {
        let num = format!("{}", state);
        let new = num.replace(&format!("{replace}"), &format!("{with}"));
        new.parse().ok()
      }
      Self::Octal => format!("{state:o}").parse().ok(),
      Self::Backspace => Some(state / 10),
    }
    .filter(|&s| s < 10000)
  }
}

impl Display for Button {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match *self {
      Button::Null => write!(f, ""),
      Button::PushDigit(d) => write!(f, "[{d}]"),
      Button::Multiply(d) => write!(f, "[*{d}]"),
      Button::Divide(d) => write!(f, "[/{d}]"),
      Button::ReplaceDigit(a, b) => write!(f, "[{a}->{b}]"),
      Button::Octal => write!(f, "[oct]"),
      Button::Backspace => write!(f, "[bksp]"),
    }
  }
}

fn print_buttons(prefix: &str, buttons: &[Button]) {
  eprint!("{prefix}");
  for button in buttons {
    eprint! {"{button}"};
  }
  eprintln!()
}

impl FromStr for Button {
  type Err = anyhow::Error;

  fn from_str(s: &str) -> Result<Self> {
    let inner = s
      .trim()
      .strip_circumfix('[', ']')
      .ok_or_else(|| anyhow::anyhow!("not a button: {s}"))?;

    match inner {
      "bksp" => Ok(Self::Backspace),
      "oct" => Ok(Self::Octal),
      s if s.starts_with('*') => {
        let num = s.strip_prefix('*').unwrap();
        Ok(Self::Multiply(num.parse()?))
      }
      s if s.starts_with('/') => {
        let num = s.strip_prefix('/').unwrap();
        Ok(Self::Divide(num.parse()?))
      }
      s if s.contains("->") => {
        let (a, b) = s.split_once("->").unwrap();
        Ok(Self::ReplaceDigit(a.parse()?, b.parse()?))
      }
      s if s.len() == 1 => Ok(Self::PushDigit(s.parse()?)),
      _ => anyhow::bail!("unknown button: {}", s),
    }
  }
}

fn execute(buttons: &[Button]) -> u32 {
  let mut state = 0;

  for b in buttons {
    state = b.execute(state).unwrap(); // this is fine for part one
  }

  state
}
#[cfg(test)]
mod test {
  use super::Button as B;
  use super::*;

  #[test]
  fn test_part_one() {
    assert_eq!(execute(&[]), 0);
    assert_eq!(execute(&[B::PushDigit(9), B::Octal, B::Backspace]), 1);
    assert_eq!(execute(&[B::PushDigit(9), B::Divide(2), B::Divide(2)]), 2);
    assert_eq!(execute(&[B::PushDigit(9), B::PushDigit(9), B::Octal]), 143);
    assert_eq!(
      execute(&[B::PushDigit(9), B::PushDigit(9), B::Octal, B::Backspace]),
      14
    );
    assert_eq!(execute(&[B::ReplaceDigit(0, 9)]), 9);

    assert_eq!(
      execute(&[
        B::PushDigit(1),
        B::PushDigit(0),
        B::PushDigit(1),
        B::ReplaceDigit(1, 9)
      ]),
      909
    );
  }

  #[test]
  fn test_overflow() {
    std::assert_matches!(B::Multiply(4).execute(2499), Some(9996));
    std::assert_matches!(B::Multiply(4).execute(2500), None);
    std::assert_matches!(B::PushDigit(4).execute(2500), None);
  }

  #[test]
  fn test_part_two() {
    let problem = AoC05::new("[1]").unwrap();
    std::assert_matches!(problem.part_two(), Ok(1234)); // 1 + 11 + 111 + 1111
    let problem = AoC05::new("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
    std::assert_matches!(problem.part_two(), Ok(35332647));
  }
}
