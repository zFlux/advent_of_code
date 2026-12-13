//! One module per day, plus the code that times and runs them.
//!
//! Each day module provides:
//!   pub fn parse(input: &str) -> Input;           // runs once, both parts use the result
//!   pub fn part_one(input: &Input) -> impl Display;
//!   pub fn part_two(input: &Input) -> impl Display;
//!
//! `Input` must own its data (no borrowing from the input text), and the part functions must
//! return a concrete type such as `u64` or `String`, not `impl Display`.

use std::fmt::Display;
use std::time::{Duration, Instant};

use crate::{Source, input_path, read_input};

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

pub const DAYS: u8 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parts {
    Both,
    One,
    Two,
}

/// Runs one day and prints each answer with its time as soon as it's computed.
pub fn run(day: u8, parts: Parts, sample: bool) -> Result<(), String> {
    macro_rules! dispatch {
        ($($n:literal => $m:ident),* $(,)?) => {
            match day {
                $($n => solve(day, parts, sample, $m::parse, $m::part_one, $m::part_two),)*
                _ => Err(format!("no such day: {day}")),
            }
        };
    }
    dispatch!(
        1 => day01, 2 => day02, 3 => day03, 4 => day04, 5 => day05, 6 => day06,
        7 => day07, 8 => day08, 9 => day09, 10 => day10, 11 => day11, 12 => day12,
    )
}

fn solve<T, A: Display, B: Display>(
    day: u8,
    parts: Parts,
    sample: bool,
    parse: fn(&str) -> T,
    part_one: fn(&T) -> A,
    part_two: fn(&T) -> B,
) -> Result<(), String> {
    let load = |source| {
        read_input(day, source).ok_or_else(|| {
            let path = input_path(day, source);
            let file = path.file_name().unwrap().to_string_lossy();
            format!("missing inputs/{file}: run scripts/fetch {day}")
        })
    };
    let want_one = parts != Parts::Two;
    let want_two = parts != Parts::One;
    let text_one = if want_one {
        Some(load(if sample { Source::Sample } else { Source::Real })?)
    } else {
        None
    };
    let text_two = if want_two {
        Some(load(if sample {
            Source::Sample2
        } else {
            Source::Real
        })?)
    } else {
        None
    };

    let mut parsed_for_two = None;
    if let Some(text) = &text_one {
        let (data, t) = timed(|| parse(text));
        println!("  parse    {:>24}  {t:.2?}", "");
        let (answer, t) = timed(|| part_one(&data));
        println!("  part 1   {answer:>24}  {t:.2?}");
        if text_two.as_ref() == Some(text) {
            parsed_for_two = Some(data);
        }
    }
    if let Some(text) = &text_two {
        let data = match parsed_for_two {
            Some(data) => data,
            None => {
                let (data, t) = timed(|| parse(text));
                println!("  parse    {:>24}  {t:.2?}", "");
                data
            }
        };
        let (answer, t) = timed(|| part_two(&data));
        println!("  part 2   {answer:>24}  {t:.2?}");
    }
    Ok(())
}

fn timed<R>(f: impl FnOnce() -> R) -> (R, Duration) {
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}
