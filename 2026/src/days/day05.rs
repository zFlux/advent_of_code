//! Day 5. Puzzle text: puzzles/day05.md (after solving part 1, re-run `scripts/fetch 5` to get part 2).

use std::collections::HashSet;

/// A microwave button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Button {
    /// `[A]`: appends the digits of A (replacing the display if it shows 0).
    Append(String),
    /// `[*A]`: multiplies by A.
    Multiply(u64),
    /// `[/A]`: divides by A, rounding down.
    Divide(u64),
    /// `[A->B]`: replaces every A in the displayed digits with B.
    Replace(String, String),
    /// `[oct]`: replaces the value with the digits of its octal representation.
    Octal,
    /// `[bksp]`: removes the rightmost digit (a single digit becomes 0).
    Backspace,
}

/// The microwave's buttons.
pub type Input = Vec<Button>;

pub fn parse(input: &str) -> Input {
    input
        .split_whitespace()
        .map(|token| {
            let label = token.trim_start_matches('[').trim_end_matches(']');
            if label == "oct" {
                Button::Octal
            } else if label == "bksp" {
                Button::Backspace
            } else if let Some(n) = label.strip_prefix('*') {
                Button::Multiply(n.parse().expect("number after *"))
            } else if let Some(n) = label.strip_prefix('/') {
                Button::Divide(n.parse().expect("number after /"))
            } else if let Some((from, to)) = label.split_once("->") {
                Button::Replace(from.to_owned(), to.to_owned())
            } else {
                assert!(
                    label.bytes().all(|c| c.is_ascii_digit()),
                    "unknown button {token}"
                );
                Button::Append(label.to_owned())
            }
        })
        .collect()
}

/// The sum of every distinct number reachable with one to three button presses.
pub fn part_one(buttons: &Input) -> u64 {
    let mut reachable = HashSet::new();
    for sequence in press_sequences(buttons, 3) {
        let display = sequence
            .iter()
            .fold(0, |value, button| press(button, value));
        reachable.insert(display);
    }
    reachable.iter().sum()
}

/// Every sequence of 1 to `max_presses` button presses, shortest first.
/// With `n` buttons that's n + n² + ... + n^max_presses sequences.
fn press_sequences(buttons: &[Button], max_presses: usize) -> Vec<Vec<&Button>> {
    let mut all = Vec::new();
    let mut previous_length: Vec<Vec<&Button>> = vec![vec![]]; // start from no presses
    for _ in 0..max_presses {
        // Extend every sequence of the previous length by each button.
        let mut this_length = Vec::new();
        for sequence in &previous_length {
            for button in buttons {
                let mut longer = sequence.clone();
                longer.push(button);
                this_length.push(longer);
            }
        }
        all.extend(this_length.iter().cloned());
        previous_length = this_length;
    }
    all
}

/// The displayed value after pressing `button` when the display shows `value`.
fn press(button: &Button, value: u64) -> u64 {
    match button {
        Button::Append(digits) => {
            if value == 0 {
                to_number(digits)
            } else {
                to_number(&format!("{value}{digits}"))
            }
        }
        Button::Multiply(n) => value * n,
        Button::Divide(n) => value / n,
        Button::Replace(from, to) => to_number(&value.to_string().replace(from.as_str(), to)),
        Button::Octal => to_number(&format!("{value:o}")),
        Button::Backspace => value / 10, // removing the last digit; a single digit becomes 0
    }
}

/// Reads a string of digits as a number (any leading zeros are dropped).
fn to_number(digits: &str) -> u64 {
    digits.parse().expect("the display overflowed u64")
}

/// The largest value the four-digit screen can show.
const SCREEN_MAX: u64 = 9999;

/// The sum of every distinct number reachable with any number of presses on a four-digit
/// screen.
///
/// A search from 0 with a to-do list of values still to explore. Each newly reached value
/// goes into `visited` and onto the to-do list; a value already in `visited` has already had
/// every button tried on it, so it's skipped. The screen can only show 0 to 9999, so this
/// explores at most 10,000 values, and `visited` ends up holding exactly the reachable ones.
pub fn part_two(buttons: &Input) -> u64 {
    let mut visited = HashSet::from([0]);
    let mut to_do = vec![0];
    while let Some(value) = to_do.pop() {
        for button in buttons {
            let next = press_on_screen(button, value);
            if visited.insert(next) {
                to_do.push(next);
            }
        }
    }
    visited.iter().sum()
}

/// Like `press`, but a press that would need more than four digits does nothing.
fn press_on_screen(button: &Button, value: u64) -> u64 {
    let next = press(button, value);
    if next > SCREEN_MAX { value } else { next }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 5;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("4268");
    const PART_ONE: Option<&str> = Some("25836");
    const PART_TWO_SAMPLE: Option<&str> = Some("35332647");
    const PART_TWO: Option<&str> = Some("38417765");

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

    /// Each button behaviour from the puzzle's descriptions.
    #[test]
    fn buttons() {
        let press_all = |label: &str, start: u64, times: usize| {
            let button = &parse(label)[0];
            (0..times).fold(start, |value, _| press(button, value))
        };
        assert_eq!(press_all("[3]", 0, 1), 3);
        assert_eq!(press_all("[3]", 0, 2), 33);
        assert_eq!(press_all("[*11]", 0, 1), 0);
        assert_eq!(press_all("[*11]", 123, 1), 1353);
        assert_eq!(press_all("[/7]", 118, 1), 16);
        assert_eq!(press_all("[/7]", 118, 2), 2);
        assert_eq!(press_all("[1->8]", 101, 1), 808);
        assert_eq!(press_all("[0->8]", 0, 1), 8);
        assert_eq!(press_all("[oct]", 123, 1), 173);
        assert_eq!(press_all("[oct]", 123, 2), 255);
        assert_eq!(press_all("[bksp]", 26, 1), 2);
        assert_eq!(press_all("[bksp]", 26, 2), 0);
        assert_eq!(press_all("[bksp]", 26, 3), 0);
    }

    #[test]
    fn parses_every_button_type() {
        use Button::*;
        assert_eq!(
            parse("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            [
                Append("9".into()),
                Multiply(9),
                Divide(2),
                Replace("1".into(), "9".into()),
                Octal,
                Backspace
            ]
        );
    }

    /// 258 sequences for the example's 6 buttons, 819 for the real input's 9.
    #[test]
    fn sequence_counts() {
        for (source, expected) in [(Sample, 258), (Real, 819)] {
            let Some(text) = crate::read_input(DAY, source) else {
                eprintln!("day 5 {source:?}: input file missing, skipping");
                continue;
            };
            assert_eq!(press_sequences(&parse(&text), 3).len(), expected);
        }
    }

    /// The puzzle's four-digit example: [*2] doubles 4096 but does nothing on 8192.
    #[test]
    fn four_digit_limit() {
        let times_two = &parse("[*2]")[0];
        assert_eq!(press_on_screen(times_two, 4096), 8192);
        assert_eq!(press_on_screen(times_two, 8192), 8192);
        assert_eq!(press_on_screen(&parse("[9]")[0], 999), 9999);
        assert_eq!(press_on_screen(&parse("[9]")[0], 9999), 9999);
    }
}
