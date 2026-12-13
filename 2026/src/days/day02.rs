//! Day 2. Puzzle text: puzzles/day02.md (after solving part 1, re-run `scripts/fetch 2` to get part 2).

/// The repeating pattern of waypoint colours. The robot starts on the first one (red).
const TRACK: &[u8] = b"roygbv";

/// The program, with each colour replaced by its position in `TRACK` (r = 0, o = 1, ... v = 5).
pub type Input = Vec<u64>;

pub fn parse(input: &str) -> Input {
    input
        .trim()
        .bytes()
        .map(|colour| {
            TRACK
                .iter()
                .position(|&c| c == colour)
                .unwrap_or_else(|| panic!("unknown colour {:?}", colour as char)) as u64
        })
        .collect()
}

/// The total distance the robot travels, starting at red.
pub fn part_one(input: &Input) -> u64 {
    let mut current = 0; // red
    let mut distance = 0;
    for &target in input {
        distance += distance_to(current, target);
        current = target;
    }
    distance
}

/// How far the robot moves from colour `current` to the next waypoint of colour `target`.
/// Moving forward gives 1 to len-1; the same colour means a full loop around the track.
fn distance_to(current: u64, target: u64) -> u64 {
    let len = TRACK.len() as u64;
    (target + len - current - 1) % len + 1
}

/// The distance travelled once the program is rearranged so every move is as long as possible.
/// The walk itself is the same as part 1.
pub fn part_two(input: &Input) -> u64 {
    part_one(&rearrange(input))
}

/// Puts the program in the order that makes every move as long as possible.
///
/// The robot uses up its current colour first (a full loop each time), then moves to the
/// nearest colour behind it on the track, and so on. So the best order is simply the track
/// backwards from red: r, v, b, g, y, o.
fn rearrange(input: &Input) -> Input {
    let len = TRACK.len() as u64;
    let mut rearranged = input.clone();
    // Track position p sorts to (len - p) % len: r = 0, v = 1, b = 2, g = 3, y = 4, o = 5.
    rearranged.sort_by_key(|&colour| (len - colour) % len);
    rearranged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 2;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("16");
    const PART_ONE: Option<&str> = Some("3969");
    const PART_TWO_SAMPLE: Option<&str> = Some("32");
    const PART_TWO: Option<&str> = Some("6463");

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
    fn part_one_other_examples() {
        assert_eq!(part_one(&parse("roygbv")), 11);
        assert_eq!(part_one(&parse("vbgyor")), 30);
        assert_eq!(part_one(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part_two_other_examples() {
        assert_eq!(part_two(&parse("vrvbvg")), 33);
        assert_eq!(part_two(&parse("groovyyoyo")), 55);
        assert_eq!(part_two(&parse("roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn part_two_sort_order() {
        // The rearranged programs from the puzzle text, and your guess for groovyyoyo.
        let sorted = |program: &str| {
            rearrange(&parse(program))
                .iter()
                .map(|&c| TRACK[c as usize] as char)
                .collect::<String>()
        };
        assert_eq!(sorted("rybryb"), "rrbbyy");
        assert_eq!(sorted("vrvbvg"), "rvvvbg");
        assert_eq!(sorted("groovyyoyo"), "rvgyyyoooo");
    }
}
