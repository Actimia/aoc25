use aoc25::aoc::AdventOfCode;
use aoc25::aoc2025;
use aoc25::aoc2026;
use aoc25::exts::duration::DurationExt;
use aoc25::time::time_try;

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
  #[arg(short, long, default_value_t = 2026)]
  year: u32,

  #[arg(short, long)]
  problem: u32,
}

fn main() -> anyhow::Result<()> {
  let args = Args::parse();

  match (args.year, args.problem) {
    (2025, 1) => aoc2025::aoc01::aoc01(),
    (2025, 2) => aoc2025::aoc02::aoc02()?,
    (2025, 3) => run_aoc::<aoc2025::aoc03::AoC03>()?,
    (2025, 4) => run_aoc::<aoc2025::aoc04::AoC04>()?,
    (2025, 5) => run_aoc::<aoc2025::aoc05::AoC05>()?,
    (2025, 6) => aoc2025::aoc06::aoc06()?,
    (2025, 7) => aoc2025::aoc07::aoc07()?,
    (2025, 8) => aoc2025::aoc08::aoc08()?,
    (2025, 9) => aoc2025::aoc09::aoc09()?,
    (2025, 10) => aoc2025::aoc10::aoc10()?,
    (2025, 11) => aoc2025::aoc11::aoc11()?,
    (2025, 12) => aoc2025::aoc12::aoc12()?,

    (2026, 1) => run_aoc::<aoc2026::aoc01::AoC01>()?,
    (2026, 2) => run_aoc::<aoc2026::aoc02::AoC02>()?,
    (2026, 3) => run_aoc::<aoc2026::aoc03::AoC03>()?,
    (2026, 4) => run_aoc::<aoc2026::aoc04::AoC04>()?,
    (2026, 5) => run_aoc::<aoc2026::aoc05::AoC05>()?,
    (2026, 6) => run_aoc::<aoc2026::aoc06::AoC06>()?,
    (2026, 7) => run_aoc::<aoc2026::aoc07::AoC07>()?,
    (2026, 8) => run_aoc::<aoc2026::aoc08::AoC08>()?,
    (2026, 9) => run_aoc::<aoc2026::aoc09::AoC09>()?,
    (2026, 10) => run_aoc::<aoc2026::aoc10::AoC10>()?,
    (2026, 11) => run_aoc::<aoc2026::aoc11::AoC11>()?,
    (2026, 12) => run_aoc::<aoc2026::aoc12::AoC12>()?,

    (_, _) => eprintln!("Unknown problem."),
  }
  Ok(())
}

pub fn run_aoc<AoC: AdventOfCode>() -> anyhow::Result<()> {
  println!("AoC Day {:02}: {}", AoC::DAY, AoC::TITLE);
  let (problem, dur) = time_try(|| AoC::parse())?;
  println!("Parsed input in {}", dur.display());

  let p1 = problem.clone();
  let (part_one, dur) = time_try(|| p1.part_one())?;
  println!("Part 1: {part_one} (in {})", dur.display());

  let (part_two, dur) = time_try(|| problem.part_two())?;
  println!("Part 2: {part_two} (in {})", dur.display());
  Ok(())
}
