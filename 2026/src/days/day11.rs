//! Day 11. Puzzle text: puzzles/day11.md (after solving part 1, re-run `scripts/fetch 11` to get part 2).

/// The item number to look up: the official North Pole hard copy of pi.
const PI: i64 = 2026;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubtractFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    Always,
    /// `if acc < Y`
    Below(i64),
    /// `if acc > Y`
    Above(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    operation: Operation,
    condition: Condition,
}

pub type Input = Vec<Instruction>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_instruction)
        .collect()
}

fn parse_instruction(line: &str) -> Instruction {
    let number = |text: &str| {
        text.parse::<i64>()
            .unwrap_or_else(|_| panic!("bad number in {line:?}"))
    };
    let rest = line
        .strip_prefix("acc = ")
        .unwrap_or_else(|| panic!("bad instruction {line:?}"));
    let (expression, condition) = match rest.split_once(" if acc ") {
        Some((expression, test)) => {
            let condition = match test.split_once(' ') {
                Some(("<", y)) => Condition::Below(number(y)),
                Some((">", y)) => Condition::Above(number(y)),
                _ => panic!("bad condition in {line:?}"),
            };
            (expression, condition)
        }
        None => (rest, Condition::Always),
    };
    let operation = if let Some(x) = expression.strip_prefix("acc + ") {
        Operation::Add(number(x))
    } else if let Some(x) = expression.strip_suffix(" - acc") {
        Operation::SubtractFrom(number(x))
    } else {
        panic!("bad expression in {line:?}");
    };
    Instruction {
        operation,
        condition,
    }
}

/// The location ID the program reports for pi's item number.
pub fn part_one(program: &Input) -> i64 {
    run(program, PI)
}

/// How many location IDs the program turns into pi's item number.
pub fn part_two(program: &Input) -> u64 {
    producing(program, PI)
        .iter()
        .map(|&(low, high)| size(low, high))
        .fold(0, |total, n| total.checked_add(n).expect("count overflow"))
}

/// Every input that `program` turns into `output`, as sorted, merged inclusive ranges.
///
/// Works backwards from `{output}`. At each instruction, a value in the target could
/// have come from a value the instruction ran on (undo the operation, keep the values
/// meeting the condition) or from a value it skipped (keep the target values failing
/// the condition). Each input takes exactly one route, so nothing is counted twice.
fn producing(program: &[Instruction], output: i64) -> Vec<(i64, i64)> {
    let mut target = vec![(output, output)];
    for instruction in program.iter().rev() {
        let (runs, skips) = condition_ranges(instruction.condition);
        let mut before = Vec::new();
        for &(low, high) in &target {
            let (from_low, from_high) = undo(instruction.operation, low, high);
            before.extend(overlap((from_low, from_high), runs));
            if let Some(skips) = skips {
                before.extend(overlap((low, high), skips));
            }
        }
        target = merge(before);
    }
    target
}

/// The values an instruction runs on and, if it has a condition, the values it skips.
fn condition_ranges(condition: Condition) -> ((i64, i64), Option<(i64, i64)>) {
    match condition {
        Condition::Always => ((i64::MIN, i64::MAX), None),
        Condition::Below(y) => ((i64::MIN, y - 1), Some((y, i64::MAX))),
        Condition::Above(y) => ((y + 1, i64::MAX), Some((i64::MIN, y))),
    }
}

/// The range of values that `operation` turns into `low..=high`.
fn undo(operation: Operation, low: i64, high: i64) -> (i64, i64) {
    let checked = |value: Option<i64>| value.expect("overflow undoing an instruction");
    match operation {
        // acc + x = v, so acc = v - x: a shift.
        Operation::Add(x) => (checked(low.checked_sub(x)), checked(high.checked_sub(x))),
        // x - acc = v, so acc = x - v: a flip, so the ends swap.
        Operation::SubtractFrom(x) => (checked(x.checked_sub(high)), checked(x.checked_sub(low))),
    }
}

fn overlap(a: (i64, i64), b: (i64, i64)) -> Option<(i64, i64)> {
    let (low, high) = (a.0.max(b.0), a.1.min(b.1));
    (low <= high).then_some((low, high))
}

/// Sorts ranges and joins any that overlap or touch, like 5..=9 and 10..=14.
fn merge(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(ranges.len());
    for (low, high) in ranges {
        match merged.last_mut() {
            Some(last) if low <= last.1.saturating_add(1) => last.1 = last.1.max(high),
            _ => merged.push((low, high)),
        }
    }
    merged
}

fn size(low: i64, high: i64) -> u64 {
    (high as i128 - low as i128 + 1)
        .try_into()
        .expect("range too large")
}

/// Runs every instruction once, top to bottom. Panics rather than wrapping on overflow.
fn run(program: &[Instruction], item: i64) -> i64 {
    program.iter().fold(item, |acc, instruction| {
        let runs = match instruction.condition {
            Condition::Always => true,
            Condition::Below(y) => acc < y,
            Condition::Above(y) => acc > y,
        };
        if !runs {
            return acc;
        }
        match instruction.operation {
            Operation::Add(x) => acc.checked_add(x),
            Operation::SubtractFrom(x) => x.checked_sub(acc),
        }
        .unwrap_or_else(|| panic!("overflow running {instruction:?} on {acc}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 11;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("3545");
    const PART_ONE: Option<&str> = Some("76525124");
    const PART_TWO_SAMPLE: Option<&str> = Some("40");
    const PART_TWO: Option<&str> = Some("141103541598548");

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
    fn parses_each_form() {
        assert_eq!(
            parse("acc = acc + -3\nacc = 93 - acc if acc > 5\nacc = acc + 10 if acc < 100\n"),
            [
                Instruction {
                    operation: Operation::Add(-3),
                    condition: Condition::Always
                },
                Instruction {
                    operation: Operation::SubtractFrom(93),
                    condition: Condition::Above(5)
                },
                Instruction {
                    operation: Operation::Add(10),
                    condition: Condition::Below(100)
                },
            ]
        );
    }

    #[test]
    fn examples_from_the_text() {
        // 11 -> 8 -> 85.
        assert_eq!(run(&parse("acc = acc + -3\nacc = 93 - acc\n"), 11), 85);
        // 90 -> 100, then the condition stops it.
        let program = parse("acc = acc + 10 if acc < 100\n");
        assert_eq!(run(&program, 90), 100);
        assert_eq!(run(&program, 100), 100);
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn overflow_panics_instead_of_wrapping() {
        run(&parse("acc = acc + 9223372036854775807\n"), 1);
    }

    fn sample() -> Input {
        parse(&std::fs::read_to_string(crate::input_path(DAY, Sample)).unwrap_or_default())
    }

    #[test]
    fn example_location_ids() {
        let program = sample();
        if program.is_empty() {
            return;
        }
        let ids: Vec<i64> = producing(&program, PI)
            .iter()
            .flat_map(|&(low, high)| low..=high)
            .collect();
        #[rustfmt::skip]
        let expected = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447,
            448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477,
            478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507,
        ];
        assert_eq!(ids, expected);
        // And running forwards over a wide window finds exactly those.
        let forwards: Vec<i64> = (-10_000..10_000)
            .filter(|&id| run(&program, id) == PI)
            .collect();
        assert_eq!(forwards, expected);
    }

    #[test]
    fn walkthrough_steps() {
        // The last two example lines, worked backwards from 2026: {2385}, then {2384, 2385}.
        let tail = parse("acc = 4769 - acc if acc < 2385\nacc = acc + -359\n");
        assert_eq!(producing(&tail[1..], PI), [(2385, 2385)]);
        assert_eq!(producing(&tail, PI), [(2384, 2385)]);
    }

    #[test]
    fn merges_touching_and_overlapping_ranges() {
        assert_eq!(
            merge(vec![(10, 14), (5, 9), (20, 20), (12, 16)]),
            [(5, 16), (20, 20)]
        );
    }

    /// Every range's ends produce pi, and the values just outside them don't (the ranges
    /// are merged, so a neighbour outside a range is outside every range).
    #[test]
    fn real_range_edges_run_forwards() {
        let Some(text) = crate::read_input(DAY, Real) else {
            return;
        };
        let program = parse(&text);
        for (low, high) in producing(&program, PI) {
            assert_eq!(run(&program, low), PI);
            assert_eq!(run(&program, high), PI);
            assert_eq!(run(&program, (low + high) / 2), PI);
            assert_ne!(run(&program, low - 1), PI);
            assert_ne!(run(&program, high + 1), PI);
        }
    }
}
