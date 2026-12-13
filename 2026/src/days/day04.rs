//! Day 4. Puzzle text: puzzles/day04.md (after solving part 1, re-run `scripts/fetch 4` to get part 2).

const UNKNOWN: u8 = b'?';

/// The barcodes, one per line, as bytes: a colour letter or `?` for an unreadable colour.
pub type Input = Vec<Vec<u8>>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.trim().as_bytes().to_vec())
        .collect()
}

/// The total number of instructions needed to reprint every barcode.
pub fn part_one(barcodes: &Input) -> u64 {
    barcodes.iter().map(|b| fewest_instructions(b) as u64).sum()
}

/// The shortest instruction list that reprints `barcode`.
///
/// The printer repeats its instructions, so instruction `k` lands on positions k, k+p, k+2p...
/// That means the order of the instructions is forced by the barcode; only the length `p` is
/// a choice. So try `p = 1, 2, 3...` and return the first length that works. The full length
/// always works, so this always finishes.
fn fewest_instructions(barcode: &[u8]) -> usize {
    let known = known_colours(barcode);
    (1..=barcode.len())
        .find(|&p| works_with_length(&known, p))
        .unwrap_or(1) // only for an empty barcode, which the input doesn't contain
}

/// The readable positions of `barcode`, as (position, colour) pairs. A `?` can never cause a
/// conflict, so these are the only positions worth checking.
fn known_colours(barcode: &[u8]) -> Vec<(usize, u8)> {
    let mut known = Vec::new();
    for (position, &colour) in barcode.iter().enumerate() {
        if colour != UNKNOWN {
            known.push((position, colour));
        }
    }
    known
}

/// Whether `p` instructions can reprint a barcode with these known colours.
///
/// Each instruction is a slot recording the colour it has to be, and they all start empty.
/// Going through the known positions in order, each one belongs to slot `position % p`:
/// an empty slot takes its colour, the same colour is fine, and a different colour is a
/// conflict, so `p` instructions can't work.
fn works_with_length(known: &[(usize, u8)], p: usize) -> bool {
    let mut slots: Vec<Option<u8>> = vec![None; p];
    for &(position, colour) in known {
        match slots[position % p] {
            None => slots[position % p] = Some(colour),
            Some(existing) if existing != colour => return false,
            Some(_) => {} // same colour: fine
        }
    }
    true
}

/// The fewest instructions for the whole input read as one long barcode, with the line
/// breaks removed.
pub fn part_two(barcodes: &Input) -> u64 {
    fewest_instructions(&barcodes.concat()) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 4;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("16");
    const PART_ONE: Option<&str> = Some("8124");
    const PART_TWO_SAMPLE: Option<&str> = Some("16");
    const PART_TWO: Option<&str> = Some("1574");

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

    /// Each of the six example barcodes on its own, with the instruction counts the puzzle
    /// gives: 3, 2, 5, 4, 1, 1. The barcodes are read from the gitignored example file.
    #[test]
    fn part_one_each_example() {
        let Some(text) = crate::read_input(DAY, Sample) else {
            eprintln!("day 4: example file missing, skipping");
            return;
        };
        let counts: Vec<usize> = parse(&text)
            .iter()
            .map(|b| fewest_instructions(b))
            .collect();
        assert_eq!(counts, [3, 2, 5, 4, 1, 1]);
    }

    #[test]
    fn length_check() {
        let works = |barcode: &str, p| works_with_length(&known_colours(barcode.as_bytes()), p);
        assert!(works("?rv", 2)); // instructions: {?, v} -> v, and {r} -> r
        assert!(!works("?rv", 1)); // r and v disagree
        assert!(!works("o??v???y", 4)); // positions 3 and 7: v and y
        assert!(works("o??v???y", 5));
        assert!(works("???", 1));
    }

    /// Part 2's example document joined into one barcode, checked against the 70-character
    /// joined barcode shown in the puzzle (by length and by the answer).
    #[test]
    fn part_two_joins_lines() {
        let Some(text) = crate::read_input(DAY, Sample2) else {
            eprintln!("day 4: part 2 example file missing, skipping");
            return;
        };
        assert_eq!(parse(&text).concat().len(), 70);
    }
}
