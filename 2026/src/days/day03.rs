//! Day 3. Puzzle text: puzzles/day03.md (after solving part 1, re-run `scripts/fetch 3` to get part 2).

use crate::util::{Grid, Point};

const TREE: u8 = b'#';

/// The map: `#` is a tree, `.` is ground.
pub type Input = Grid<u8>;

pub fn parse(input: &str) -> Input {
    Grid::parse(input)
}

/// The number of grid-aligned squares with a tree at all four corners.
///
/// Tries every square size from the largest that fits down to 2x2, and for each size every
/// top-left position where a square of that size fits on the map. Each square has exactly
/// one top-left corner and one size, so each is counted exactly once.
pub fn part_one(map: &Input) -> u64 {
    let largest = map.width.min(map.height);
    let mut total = 0;
    for size in (2..=largest).rev() {
        for y in 0..=map.height - size {
            for x in 0..=map.width - size {
                if is_square(map, Point::new(x as i64, y as i64), size) {
                    total += 1;
                }
            }
        }
    }
    total
}

/// Whether there's a tree at all four corners of the `size` x `size` square whose top-left
/// corner is `top_left`. The other corners are `size - 1` steps away.
///
/// The top-left corner is checked first, and `&&` stops at the first corner without a tree.
/// Most of the map is ground, so most checks end after that one lookup.
fn is_square(map: &Input, top_left: Point, size: usize) -> bool {
    let offset = size as i64 - 1;
    let tree_at = |dx, dy| map[top_left + Point::new(dx, dy)] == TREE;
    tree_at(0, 0) && tree_at(offset, 0) && tree_at(0, offset) && tree_at(offset, offset)
}

/// The number of squares at any rotation with a tree at all four corners.
///
/// Builds squares from pairs of trees instead of trying every position. Scanning the map
/// from the top left, each tree is paired with every tree found before it (so on the same
/// row or above) that is strictly to its left. That pair is a possible edge, and each one is
/// checked as soon as it's found.
///
/// Every square has exactly two such edges, an upper one and a lower one parallel to it.
/// The corner check only looks below the edge, so only the upper edge finds the square and
/// each square is counted once.
pub fn part_two(map: &Input) -> u64 {
    let trees: Vec<Point> = map
        .iter()
        .filter(|&(_, &c)| c == TREE)
        .map(|(p, _)| p)
        .collect();
    let mut total = 0;
    for (i, &tree) in trees.iter().enumerate() {
        for &earlier in &trees[..i] {
            if earlier.x < tree.x && has_square_below(map, earlier, tree) {
                total += 1;
            }
        }
    }
    total
}

/// Whether the edge from `left` to `right` is the top edge of a square: that is, whether
/// there are trees at the two corners below it. Those are the edge turned 90° to point down,
/// added to each end: if the edge is (dx, dy), they're at `left + (-dy, dx)` and
/// `right + (-dy, dx)`. Corners off the map don't count.
fn has_square_below(map: &Input, left: Point, right: Point) -> bool {
    let edge = right - left;
    let down = Point::new(-edge.y, edge.x);
    let tree_at = |p| map.get(p) == Some(&TREE);
    tree_at(left + down) && tree_at(right + down)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 3;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("1");
    const PART_ONE: Option<&str> = Some("392");
    const PART_TWO_SAMPLE: Option<&str> = Some("6");
    const PART_TWO: Option<&str> = Some("1976");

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

    /// The ten part 1 example maps from the puzzle, each checked against its expected count.
    #[test]
    fn part_one_examples() {
        check_examples("day03.examples.txt", 10, part_one);
    }

    /// The eight part 2 example maps from the puzzle, each checked against its expected count.
    #[test]
    fn part_two_examples() {
        check_examples("day03.examples2.txt", 8, part_two);
    }

    /// The examples are puzzle text, so they live in gitignored files in `inputs/` rather
    /// than in this file. Each example is a `= <expected count>` line followed by the map,
    /// with a blank line between examples. Skipped if the file is missing.
    fn check_examples(file: &str, count: usize, part: fn(&Input) -> u64) {
        let path = crate::input_path(DAY, Sample).with_file_name(file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            eprintln!("day 3: {} missing, skipping", path.display());
            return;
        };
        let examples: Vec<&str> = text
            .split("\n\n")
            .filter(|e| !e.trim().is_empty())
            .collect();
        assert_eq!(examples.len(), count, "wrong number of examples in {file}");
        for (i, example) in examples.iter().enumerate() {
            let (header, map) = example.trim().split_once('\n').unwrap();
            let expected: u64 = header.trim_start_matches("= ").parse().unwrap();
            assert_eq!(
                part(&parse(map)),
                expected,
                "{file} example {} wrong:\n{map}",
                i + 1
            );
        }
    }
}
