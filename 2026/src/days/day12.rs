//! Day 12. Puzzle text: puzzles/day12.md (after solving part 1, re-run `scripts/fetch 12` to get part 2).

pub type Input = Vec<String>;

pub fn parse(input: &str) -> Input {
    input.lines().map(str::to_owned).collect()
}

pub fn part_one(input: &Input) -> u64 {
    let _ = input;
    todo!("day 12 part one")
}

pub fn part_two(input: &Input) -> u64 {
    let _ = input;
    todo!("day 12 part two")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 12;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = None;
    const PART_ONE: Option<&str> = None;
    const PART_TWO_SAMPLE: Option<&str> = None;
    const PART_TWO: Option<&str> = None;

    #[test]
    fn part_one_sample() {
        check(DAY, Sample, parse, part_one, PART_ONE_SAMPLE);
    }

    #[test]
    fn part_one_real() {
        check(DAY, Real, parse, part_one, PART_ONE);
    }

    #[test]
    fn part_two_sample() {
        check(DAY, Sample2, parse, part_two, PART_TWO_SAMPLE);
    }

    #[test]
    fn part_two_real() {
        check(DAY, Real, parse, part_two, PART_TWO);
    }
}
