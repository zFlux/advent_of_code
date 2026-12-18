//! Day 6. Puzzle text: puzzles/day06.md (after solving part 1, re-run `scripts/fetch 6` to get part 2).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::util::Point;

/// Each light's ID mapped to the IDs of the lights it's wired to.
///
/// Wires go both ways, and the manual may list a wire under either light or both, so each
/// wire is recorded in both directions and the sets drop any duplicates.
pub type Input = HashMap<u64, HashSet<u64>>;

pub fn parse(input: &str) -> Input {
    let mut wires: Input = HashMap::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        let (light, others) = line.trim().split_once('-').expect("a line like 5-7,6,2");
        let light: u64 = light.parse().expect("a light ID");
        for other in others.split(',') {
            let other: u64 = other.parse().expect("a light ID");
            wires.entry(light).or_default().insert(other);
            wires.entry(other).or_default().insert(light);
        }
    }
    wires
}

/// The ID of the light exactly in the middle of the grid.
///
/// Peels the grid like an onion. Layer 0 is every edge light (fewer than 4 neighbours).
/// Each next layer is the not-yet-visited neighbours of the current layer, which can only be
/// one step further in. When a step finds nothing new, the last layer found is the middle.
pub fn part_one(wires: &Input) -> u64 {
    let mut layer: Vec<u64> = wires
        .iter()
        .filter(|(_, neighbours)| neighbours.len() < 4)
        .map(|(&light, _)| light)
        .collect();
    let mut visited: HashSet<u64> = layer.iter().copied().collect();

    loop {
        let mut next_layer = Vec::new();
        for light in &layer {
            for &neighbour in &wires[light] {
                if visited.insert(neighbour) {
                    next_layer.push(neighbour);
                }
            }
        }
        if next_layer.is_empty() {
            break;
        }
        layer = next_layer;
    }

    // An odd-sized grid ends on a single light; an even-sized one has no single middle.
    assert_eq!(
        layer.len(),
        1,
        "no single middle light: the last layer is {layer:?}"
    );
    layer[0]
}

/// Where three lights must go to orient the grid, and which light's coordinates we want.
/// These come from the puzzle text rather than the input.
pub struct Placement {
    pub anchors: [(u64, Point); 3],
    pub target: u64,
}

/// Part 2's placement for the real input.
pub const REAL_PLACEMENT: Placement = Placement {
    anchors: [
        (1, Point::new(47, 30)),
        (2, Point::new(29, 59)),
        (3, Point::new(56, 35)),
    ],
    target: 2026,
};

/// The coordinates, as "x,y", of light 2026 once the grid is placed.
pub fn part_two(wires: &Input) -> String {
    let p = place(wires, &REAL_PLACEMENT);
    format!("{},{}", p.x, p.y)
}

/// The real coordinates of `placement.target` once the grid is placed so the three anchor
/// lights land on their given coordinates.
///
/// Each light's grid position (row, column) is known from `grid_positions`. The placement
/// turns a grid position into coordinates as
///     coordinates = anchor_1 + rows_from_anchor_1 * row_step + columns_from_anchor_1 * col_step
/// where `row_step` and `col_step` are what one step down a row or along a column adds.
/// Anchors 2 and 3 give two equations for those two unknown steps, which are solved below.
/// Nothing is assumed about the steps, so any rotation or flip (or scaling) works.
pub fn place(wires: &Input, placement: &Placement) -> Point {
    let grid = grid_positions(wires);
    let position = |light: u64| {
        *grid
            .get(&light)
            .unwrap_or_else(|| panic!("there's no light {light}"))
    };

    let [(light1, coords1), (light2, coords2), (light3, coords3)] = placement.anchors;
    let (row1, col1) = position(light1);
    // Rows and columns from anchor 1 to anchors 2 and 3, and the coordinate change for each.
    let (a, b) = minus(position(light2), (row1, col1));
    let (c, d) = minus(position(light3), (row1, col1));
    let (change2, change3) = (coords2 - coords1, coords3 - coords1);

    // Solve  a*row_step + b*col_step = change2  and  c*row_step + d*col_step = change3.
    let det = a * d - b * c;
    assert!(
        det != 0,
        "the three anchor lights are in a line, so they can't fix the grid"
    );
    let solve = |p: i64, q: i64| {
        assert!(
            p % det == 0 && q % det == 0,
            "the anchors don't fit a whole-number grid"
        );
        Point::new(p / det, q / det)
    };
    let row_step = solve(d * change2.x - b * change3.x, d * change2.y - b * change3.y);
    let col_step = solve(a * change3.x - c * change2.x, a * change3.y - c * change2.y);

    let (rows, cols) = minus(position(placement.target), (row1, col1));
    coords1 + row_step * rows + col_step * cols
}

/// Every light's (row, column) in the untangled grid, with an arbitrary corner A at (0, 0)
/// and an adjacent corner B at (0, size - 1). Which corner and which way round doesn't
/// matter: `place` works out the orientation from the anchors.
///
/// A light's distance (in wires) from A is `row + column`, and from B is
/// `row + (size - 1 - column)`. Solving those two gives its row and column.
fn grid_positions(wires: &Input) -> HashMap<u64, (i64, i64)> {
    let size = wires.len().isqrt() as i64;
    assert_eq!(
        (size * size) as usize,
        wires.len(),
        "the lights don't form a square"
    );

    let mut corners: Vec<u64> = wires
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    corners.sort(); // so the same corner is picked every run
    let from_a = distances_from(wires, corners[0]);
    // An adjacent corner is one side's length away; the opposite corner is twice that.
    let corner_b = *corners
        .iter()
        .find(|corner| from_a[corner] == size - 1)
        .expect("a corner adjacent to the first");
    let from_b = distances_from(wires, corner_b);

    wires
        .keys()
        .map(|&light| {
            let column = (from_a[&light] - from_b[&light] + size - 1) / 2;
            let row = from_a[&light] - column;
            (light, (row, column))
        })
        .collect()
}

/// The fewest wires from `start` to every light (a breadth-first search).
fn distances_from(wires: &Input, start: u64) -> HashMap<u64, i64> {
    let mut distance = HashMap::from([(start, 0)]);
    let mut to_do = VecDeque::from([start]);
    while let Some(light) = to_do.pop_front() {
        let next = distance[&light] + 1;
        for &neighbour in &wires[&light] {
            // Only the first time a light is reached gives its shortest distance.
            if let Entry::Vacant(slot) = distance.entry(neighbour) {
                slot.insert(next);
                to_do.push_back(neighbour);
            }
        }
    }
    distance
}

fn minus((r1, c1): (i64, i64), (r2, c2): (i64, i64)) -> (i64, i64) {
    (r1 - r2, c1 - c2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 6;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("6");
    const PART_ONE: Option<&str> = Some("1591");
    const PART_TWO_SAMPLE: Option<&str> = None;
    const PART_TWO: Option<&str> = Some("43,53");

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
    fn wires_go_both_ways_without_duplicates() {
        // 1-2 listed under both lights, plus 2-3 only under light 3.
        let wires = parse("1-2\n2-1\n3-2\n");
        assert_eq!(wires[&1], HashSet::from([2]));
        assert_eq!(wires[&2], HashSet::from([1, 3]));
        assert_eq!(wires[&3], HashSet::from([2]));
    }

    #[test]
    #[should_panic(expected = "no single middle light")]
    fn even_grid_has_no_middle() {
        // A 4x4 grid of lights numbered row by row: the last layer is the central 2x2.
        let mut manual = String::new();
        for row in 0..4 {
            for col in 0..4 {
                let id = row * 4 + col + 1;
                if col < 3 {
                    manual += &format!("{id}-{}\n", id + 1);
                }
                if row < 3 {
                    manual += &format!("{id}-{}\n", id + 4);
                }
            }
        }
        part_one(&parse(&manual));
    }

    /// The puzzle's example placement: lights 1, 2, 3 at 11,20 / 10,22 / 12,20 put light 7
    /// at 12,22. (Part 2's usual example test can't be used, since the example has its own
    /// anchor coordinates and asks about light 7 rather than 2026.)
    #[test]
    fn example_placement() {
        let Some(text) = crate::read_input(DAY, Sample) else {
            eprintln!("day 6: example file missing, skipping");
            return;
        };
        let placement = Placement {
            anchors: [
                (1, Point::new(11, 20)),
                (2, Point::new(10, 22)),
                (3, Point::new(12, 20)),
            ],
            target: 7,
        };
        assert_eq!(place(&parse(&text), &placement), Point::new(12, 22));
    }

    #[test]
    fn grid_positions_follow_the_wires() {
        let Some(text) = crate::read_input(DAY, Real) else {
            eprintln!("day 6: input missing, skipping");
            return;
        };
        let wires = parse(&text);
        let grid = grid_positions(&wires);
        // Every light is on the 41x41 grid, each position is used once, and every wire joins
        // two lights exactly one row or one column apart.
        assert!(
            grid.values()
                .all(|&(r, c)| (0..41).contains(&r) && (0..41).contains(&c))
        );
        assert_eq!(grid.values().collect::<HashSet<_>>().len(), 41 * 41);
        for (light, neighbours) in &wires {
            for neighbour in neighbours {
                let (dr, dc) = minus(grid[light], grid[neighbour]);
                assert_eq!(
                    dr.abs() + dc.abs(),
                    1,
                    "{light} and {neighbour} aren't adjacent"
                );
            }
        }
    }

    #[test]
    fn anchors_land_where_they_should() {
        let Some(text) = crate::read_input(DAY, Real) else {
            eprintln!("day 6: input missing, skipping");
            return;
        };
        let wires = parse(&text);
        for (light, coords) in REAL_PLACEMENT.anchors {
            let placement = Placement {
                anchors: REAL_PLACEMENT.anchors,
                target: light,
            };
            assert_eq!(place(&wires, &placement), coords);
        }
    }
}
