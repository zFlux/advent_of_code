//! Day 1. Puzzle text: puzzles/day01.md (after solving part 1, re-run `scripts/fetch 1` to get part 2).

use std::cmp::Reverse;
use std::collections::HashMap;

/// The container ID numbers, one per line.
pub type Input = Vec<u64>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.trim()
                .parse()
                .expect("each line should be an ID number")
        })
        .collect()
}

/// The product of the three most common IDs.
pub fn part_one(input: &Input) -> u64 {
    // Sort by frequency, most common first.
    let mut by_frequency = id_frequencies(input);
    by_frequency.sort_by_key(|&(_, frequency)| Reverse(frequency));

    product_of_first_three(&by_frequency)
}

/// The product of the three least common IDs.
pub fn part_two(input: &Input) -> u64 {
    // Sort by frequency, least common first.
    let mut by_frequency = id_frequencies(input);
    by_frequency.sort_by_key(|&(_, frequency)| frequency);

    product_of_first_three(&by_frequency)
}

/// Every distinct ID paired with how many times it appears, as a list of (id, frequency).
fn id_frequencies(input: &Input) -> Vec<(u64, u64)> {
    // Map each ID to how many times it appears: an ID seen for the first time starts at 1,
    // and each repeat adds 1.
    let mut frequencies: HashMap<u64, u64> = HashMap::new();
    for &id in input {
        *frequencies.entry(id).or_insert(0) += 1;
    }
    frequencies.into_iter().collect()
}

fn product_of_first_three(by_frequency: &[(u64, u64)]) -> u64 {
    by_frequency.iter().take(3).map(|&(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 1;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("186276");
    const PART_ONE: Option<&str> = Some("84238448");
    const PART_TWO_SAMPLE: Option<&str> = Some("193050");
    const PART_TWO: Option<&str> = Some("388672872");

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
