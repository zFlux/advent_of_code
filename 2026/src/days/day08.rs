//! Day 8. Puzzle text: puzzles/day08.md (after solving part 1, re-run `scripts/fetch 8` to get part 2).

pub struct Input {
    seed: Vec<u8>,
    /// 1-indexed position of the password's first letter.
    start: usize,
    length: usize,
}

pub fn parse(input: &str) -> Input {
    let mut seed = None;
    let mut start = None;
    let mut length = None;
    for line in input.lines() {
        let Some((key, value)) = line.split_once(": ") else {
            continue;
        };
        match key {
            "Seed" => seed = Some(value.as_bytes().to_vec()),
            "Password start" => start = value.parse().ok(),
            "Password length" => length = value.parse().ok(),
            _ => panic!("unknown line {line:?}"),
        }
    }
    Input {
        seed: seed.expect("no seed"),
        start: start.expect("no password start"),
        length: length.expect("no password length"),
    }
}

pub fn part_one(input: &Input) -> String {
    // Only build as far as the password's last letter, so the password is the tail.
    let letters = grow(&input.seed, input.start - 1 + input.length);
    String::from_utf8(letters[input.start - 1..].to_vec()).unwrap()
}

/// The security change: part 2's password starts this much further along.
const START_SHIFT: u64 = 100_000_000_000_000;

pub fn part_two(input: &Input) -> String {
    let start = input.start as u64 + START_SHIFT;
    (start..start + input.length as u64)
        .map(|position| letter_at(&input.seed, position) as char)
        .collect()
}

/// The letter at 1-indexed `position`, found without building the string: walk
/// back to where each letter was copied from until the position is in the seed.
fn letter_at(seed: &[u8], mut position: u64) -> u8 {
    let seed_len = seed.len() as u64;
    while position > seed_len {
        let step = step_that_wrote(seed_len, position);
        // Step N writes positions N..=2N-1 last-first, so its kth letter is from 2N - k.
        let k = position - length_after(seed_len, step - 1);
        position = 2 * step - k;
    }
    seed[position as usize - 1]
}

/// Length of the string after `step` steps: the seed plus a staircase of 1 + 2 + ... + step.
fn length_after(seed_len: u64, step: u64) -> u64 {
    seed_len + step * (step + 1) / 2
}

/// The step N with `length_after(N - 1) < position <= length_after(N)`.
/// The staircase is about half an N x N square, so N is about sqrt(2 * (position - seed));
/// the estimate can be off by one, so nudge it until it fits.
fn step_that_wrote(seed_len: u64, position: u64) -> u64 {
    let mut step = (2 * (position - seed_len)).isqrt().max(1);
    while length_after(seed_len, step) < position {
        step += 1;
    }
    while length_after(seed_len, step - 1) >= position {
        step -= 1;
    }
    step
}

/// Grows the seed until it is exactly `size` letters long. Step N (1-indexed)
/// appends the N letters starting at the Nth letter, last one first.
fn grow(seed: &[u8], size: usize) -> Vec<u8> {
    let mut letters = Vec::with_capacity(size.max(seed.len()));
    letters.extend_from_slice(seed);
    let mut step = 1;
    while letters.len() < size {
        let first = step - 1; // 0-indexed position of the Nth letter
        assert!(
            first + step <= letters.len(),
            "step {step} reads past the end"
        );
        for index in (first..first + step).rev() {
            if letters.len() == size {
                break;
            }
            letters.push(letters[index]);
        }
        step += 1;
    }
    letters
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 8;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("dceacbed");
    const PART_ONE: Option<&str> = Some("ktwbdknvwtcdktwb");
    const PART_TWO_SAMPLE: Option<&str> = Some("edebcaac");
    const PART_TWO: Option<&str> = Some("dctnvwwtkdctnvdb");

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

    #[test]
    fn eleven_steps_of_the_example() {
        let expected = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        assert_eq!(grow(b"abcde", expected.len()), expected.as_bytes());
    }

    #[test]
    fn stops_partway_through_a_step() {
        // After 3 steps: "abcdeacbedc"; step 4 would add "caed", stop after "ca".
        assert_eq!(grow(b"abcde", 13), b"abcdeacbedcca");
    }

    #[test]
    fn finds_the_step_that_wrote_a_position() {
        // Seed of 5: step 3 writes 9..=11, step 9 writes 42..=50, step 10 writes 51..=60.
        assert_eq!(step_that_wrote(5, 10), 3);
        assert_eq!(step_that_wrote(5, 50), 9);
        assert_eq!(step_that_wrote(5, 51), 10); // the square-root estimate says 9
        assert_eq!(step_that_wrote(5, 60), 10);
        assert_eq!(step_that_wrote(5, 6), 1);
    }

    #[test]
    fn walk_from_position_60() {
        // 60 -> 10 -> 4, which is 'd' in the seed.
        assert_eq!(letter_at(b"abcde", 60), b'd');
    }

    #[test]
    fn walking_back_agrees_with_growing() {
        for seed in [&b"abcde"[..], b"nctkdbwv", b"xy"] {
            let letters = grow(seed, 5000);
            for (index, &letter) in letters.iter().enumerate() {
                assert_eq!(
                    letter_at(seed, index as u64 + 1),
                    letter,
                    "position {}",
                    index + 1
                );
            }
        }
    }
}
