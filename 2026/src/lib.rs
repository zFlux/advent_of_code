//! Advent of Code 2026: shared plumbing for the day modules, the runner and the tests.

pub mod days;
pub mod util;

use std::fmt::Display;
use std::path::PathBuf;

/// Which input file to read for a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// `inputs/dayNN.txt`: your real puzzle input.
    Real,
    /// `inputs/dayNN.sample.txt`: the puzzle's example input.
    Sample,
    /// `inputs/dayNN.sample2.txt`: a separate part-two example, if the puzzle has one.
    /// Falls back to `Sample` when the file doesn't exist.
    Sample2,
}

pub fn input_path(day: u8, source: Source) -> PathBuf {
    let name = match source {
        Source::Real => format!("day{day:02}.txt"),
        Source::Sample => format!("day{day:02}.sample.txt"),
        Source::Sample2 => format!("day{day:02}.sample2.txt"),
    };
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(name)
}

pub fn read_input(day: u8, source: Source) -> Option<String> {
    match std::fs::read_to_string(input_path(day, source)) {
        Ok(text) => Some(text),
        Err(_) if source == Source::Sample2 => read_input(day, Source::Sample),
        Err(_) => None,
    }
}

/// Test helper: parses the input and checks one part's answer against `expected`.
///
/// A test is skipped, rather than failed, when `expected` is `None` (not solved yet)
/// or the input file is missing (for example on a fresh clone, since inputs are gitignored).
#[track_caller]
pub fn check<T, R: Display>(
    day: u8,
    source: Source,
    parse: impl Fn(&str) -> T,
    part: impl Fn(&T) -> R,
    expected: Option<&str>,
) {
    let Some(expected) = expected else {
        eprintln!("day {day} {source:?}: no expected answer yet, skipping");
        return;
    };
    let Some(input) = read_input(day, source) else {
        eprintln!("day {day} {source:?}: input file missing, skipping");
        return;
    };
    assert_eq!(part(&parse(&input)).to_string(), expected);
}
