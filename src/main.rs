use std::env;
use std::process::ExitCode;
use std::time::Instant;

use aoc2026::days::{day01, day02};
use aoc2026::utils::try_read_input;

const USAGE: &str = "\
Usage: aoc2026 <day> [part]

  <day>   Day number, 1-25
  [part]  1 or 2. Omit to run both parts.

Example: cargo run --release -- 1 2";

type Solver = fn(&str) -> String;

/// Maps a day number to its (part1, part2) solvers. Add a match arm per new day.
fn solvers(day: u8) -> Option<(Solver, Solver)> {
    match day {
        1 => Some((day01::part1, day01::part2)),
        2 => Some((day02::part1, day02::part2)),
        _ => None,
    }
}

struct Args {
    day: u8,
    part: Option<u8>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let day_arg = args.next().ok_or("missing <day> argument")?;
    let day: u8 = day_arg
        .parse()
        .map_err(|_| format!("<day> must be a number, got '{day_arg}'"))?;
    if !(1..=25).contains(&day) {
        return Err(format!("<day> must be between 1 and 25, got {day}"));
    }

    let part = match args.next() {
        None => None,
        Some(p) => match p.as_str() {
            "1" => Some(1),
            "2" => Some(2),
            other => return Err(format!("[part] must be 1 or 2, got '{other}'")),
        },
    };

    if let Some(extra) = args.next() {
        return Err(format!("unexpected extra argument '{extra}'"));
    }

    Ok(Args { day, part })
}

fn run_part(day: u8, part: u8, solve: Solver, input: &str) {
    let start = Instant::now();
    let answer = solve(input);
    let elapsed = start.elapsed();
    println!("Day {day:02} part {part}: {answer}  ({elapsed:?})");
}

fn main() -> ExitCode {
    let args = match parse_args(env::args().skip(1)) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("error: {msg}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let Some((part1, part2)) = solvers(args.day) else {
        eprintln!(
            "error: day {} is not implemented yet (add a match arm in src/main.rs)",
            args.day
        );
        return ExitCode::from(2);
    };

    let input = match try_read_input(args.day) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "error: could not read puzzle input for day {:02} ({e}). \
                 Place it at inputs/day{:02}.txt",
                args.day, args.day
            );
            return ExitCode::from(1);
        }
    };

    match args.part {
        Some(1) => run_part(args.day, 1, part1, &input),
        Some(2) => run_part(args.day, 2, part2, &input),
        _ => {
            run_part(args.day, 1, part1, &input);
            run_part(args.day, 2, part2, &input);
        }
    }

    ExitCode::SUCCESS
}
