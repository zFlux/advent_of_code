//! Day 12. Puzzle text: puzzles/day12.md (after solving part 1, re-run `scripts/fetch 12` to get part 2).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const FLOOR: u8 = b'.';
/// The whole workshop is one room `T`, deployed in recursive mode.
const WORKSHOP: u8 = b'T';
const EXPANSIONS: usize = 8;

/// Ways in and out of a block. The four doors are the middles of its sides; the last two
/// stand for "anywhere along the left edge" (only a start) and "anywhere along the right
/// edge" (only an end).
const LEFT: usize = 0;
const RIGHT: usize = 1;
const UP: usize = 2;
const DOWN: usize = 3;
const ANY_LEFT: usize = 4;
const ANY_RIGHT: usize = 5;
const PORTS: usize = 6;
const DOORS: [usize; 4] = [LEFT, RIGHT, UP, DOWN];

const UNREACHABLE: u64 = u64::MAX;

/// Fewest steps between ports of one block: `table[from][to]`.
type Table = [[u64; PORTS]; PORTS];

pub struct Room {
    /// Recursive mode: the room names to fill this room with.
    template: Vec<Vec<u8>>,
    /// Mundane mode: walls and floor.
    layout: Vec<Vec<u8>>,
}

/// Every room, by name. All rooms are the same odd size, in both modes.
pub struct Input {
    rooms: HashMap<u8, Room>,
}

pub fn parse(input: &str) -> Input {
    let rooms: HashMap<u8, Room> = input
        .split("Room \"")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let (name, rest) = block.split_once("\":").expect("bad room header");
            let mut diagrams = rest.split("\n\n").map(str::trim).filter(|d| !d.is_empty());
            let mut grid = || -> Vec<Vec<u8>> {
                diagrams
                    .next()
                    .expect("missing diagram")
                    .lines()
                    .map(|l| l.as_bytes().to_vec())
                    .collect()
            };
            let template = grid();
            let layout = grid();
            (name.as_bytes()[0], Room { template, layout })
        })
        .collect();
    let size = rooms[&WORKSHOP].template.len();
    for room in rooms.values() {
        for grid in [&room.template, &room.layout] {
            assert!(
                grid.len() == size && grid.iter().all(|row| row.len() == size),
                "rooms differ in size"
            );
        }
    }
    assert!(
        size % 2 == 1,
        "rooms need a middle row and column for their doors"
    );
    Input { rooms }
}

/// Fewest steps across the workshop after eight recursive expansions.
pub fn part_one(input: &Input) -> u64 {
    fewest_steps(input, EXPANSIONS)
}

pub fn part_two(input: &Input) -> u64 {
    let _ = input;
    todo!("day 12 part two")
}

/// Fewest steps from the left edge to the right edge, without building the map.
///
/// A block's insides only depend on its room name and level, so work up the levels:
/// level 0 is each room in mundane mode, and level k is a room in recursive mode filled
/// with level k-1 blocks. For each, keep only the fewest steps between its ports.
///
/// Assumes paths cross between blocks only through the blocks' middle doors. That is
/// exactly true for mundane rooms; for bigger blocks it's checked against brute force
/// in the tests.
fn fewest_steps(input: &Input, expansions: usize) -> u64 {
    let mut tables: HashMap<u8, Table> = input
        .rooms
        .iter()
        .map(|(&name, room)| (name, mundane_table(&room.layout)))
        .collect();
    for _ in 0..=expansions {
        tables = input
            .rooms
            .iter()
            .map(|(&name, room)| (name, recursive_table(&room.template, &tables)))
            .collect();
    }
    let steps = tables[&WORKSHOP][ANY_LEFT][ANY_RIGHT];
    assert_ne!(steps, UNREACHABLE, "no way across the workshop");
    steps
}

/// Ports of a block, as (row, column) of the tile or sub-block they sit on.
fn door_position(door: usize, size: usize) -> (usize, usize) {
    let middle = size / 2;
    match door {
        LEFT => (middle, 0),
        RIGHT => (middle, size - 1),
        UP => (0, middle),
        DOWN => (size - 1, middle),
        _ => unreachable!(),
    }
}

/// Level 0: breadth-first search inside one mundane room from each port.
fn mundane_table(layout: &[Vec<u8>]) -> Table {
    let size = layout.len();
    let mut table = [[UNREACHABLE; PORTS]; PORTS];
    for from in [LEFT, RIGHT, UP, DOWN, ANY_LEFT] {
        let starts: Vec<(usize, usize)> = if from == ANY_LEFT {
            (0..size).map(|row| (row, 0)).collect()
        } else {
            vec![door_position(from, size)]
        };
        let mut steps = vec![vec![UNREACHABLE; size]; size];
        let mut queue = VecDeque::new();
        for (row, col) in starts {
            if layout[row][col] == FLOOR {
                steps[row][col] = 0;
                queue.push_back((row, col));
            }
        }
        while let Some((row, col)) = queue.pop_front() {
            let next = [
                (row.wrapping_sub(1), col),
                (row + 1, col),
                (row, col.wrapping_sub(1)),
                (row, col + 1),
            ];
            for (r, c) in next {
                if r < size && c < size && layout[r][c] == FLOOR && steps[r][c] == UNREACHABLE {
                    steps[r][c] = steps[row][col] + 1;
                    queue.push_back((r, c));
                }
            }
        }
        for to in DOORS {
            let (row, col) = door_position(to, size);
            table[from][to] = steps[row][col];
        }
        table[from][ANY_RIGHT] = (0..size).map(|row| steps[row][size - 1]).min().unwrap();
    }
    table
}

/// Level k: Dijkstra over the template's grid of sub-blocks, each with its six ports.
/// Crossing a sub-block costs what its table says; stepping through a door into the
/// neighbouring sub-block's facing door costs 1.
fn recursive_table(template: &[Vec<u8>], below: &HashMap<u8, Table>) -> Table {
    let size = template.len();
    let sub = |row: usize, col: usize| &below[&template[row][col]];
    let mut table = [[UNREACHABLE; PORTS]; PORTS];
    for from in [LEFT, RIGHT, UP, DOWN, ANY_LEFT] {
        let starts: Vec<(usize, usize, usize)> = if from == ANY_LEFT {
            (0..size).map(|row| (row, 0, ANY_LEFT)).collect()
        } else {
            let (row, col) = door_position(from, size);
            vec![(row, col, from)]
        };
        let mut steps: HashMap<(usize, usize, usize), u64> = HashMap::new();
        let mut queue = BinaryHeap::new();
        for start in starts {
            steps.insert(start, 0);
            queue.push(Reverse((0, start)));
        }
        while let Some(Reverse((here, (row, col, port)))) = queue.pop() {
            if steps[&(row, col, port)] < here {
                continue;
            }
            let mut moves: Vec<(u64, (usize, usize, usize))> = Vec::new();
            // Across this sub-block to another of its ports.
            if port != ANY_RIGHT {
                for to in [LEFT, RIGHT, UP, DOWN, ANY_RIGHT] {
                    let cost = sub(row, col)[port][to];
                    if to != port && cost != UNREACHABLE {
                        moves.push((here + cost, (row, col, to)));
                    }
                }
            }
            // Through a door into the neighbour's facing door.
            let neighbour = match port {
                LEFT if col > 0 => Some((row, col - 1, RIGHT)),
                RIGHT if col + 1 < size => Some((row, col + 1, LEFT)),
                UP if row > 0 => Some((row - 1, col, DOWN)),
                DOWN if row + 1 < size => Some((row + 1, col, UP)),
                _ => None,
            };
            moves.extend(neighbour.map(|n| (here + 1, n)));
            for (cost, node) in moves {
                if steps.get(&node).is_none_or(|&best| cost < best) {
                    steps.insert(node, cost);
                    queue.push(Reverse((cost, node)));
                }
            }
        }
        for to in DOORS {
            let (row, col) = door_position(to, size);
            table[from][to] = steps.get(&(row, col, to)).copied().unwrap_or(UNREACHABLE);
        }
        table[from][ANY_RIGHT] = (0..size)
            .filter_map(|row| steps.get(&(row, size - 1, ANY_RIGHT)).copied())
            .min()
            .unwrap_or(UNREACHABLE);
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 12;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("19472200");
    const PART_ONE: Option<&str> = Some("1063592332412480");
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

    /// Builds the whole map after `expansions` and breadth-first searches it: only
    /// possible for small maps, but obviously right.
    fn brute_force(input: &Input, expansions: usize) -> u64 {
        let size = input.rooms[&WORKSHOP].template.len();
        let mut names = input.rooms[&WORKSHOP].template.clone();
        for _ in 0..expansions {
            names = names
                .iter()
                .flat_map(|row| {
                    (0..size).map(move |r| {
                        row.iter()
                            .flat_map(|name| input.rooms[name].template[r].clone())
                            .collect()
                    })
                })
                .collect();
        }
        let map: Vec<Vec<u8>> = names
            .iter()
            .flat_map(|row| {
                (0..size).map(move |r| {
                    row.iter()
                        .flat_map(|name| input.rooms[name].layout[r].clone())
                        .collect()
                })
            })
            .collect();
        let (height, width) = (map.len(), map[0].len());
        let mut steps = vec![vec![UNREACHABLE; width]; height];
        let mut queue = VecDeque::new();
        for row in 0..height {
            if map[row][0] == FLOOR {
                steps[row][0] = 0;
                queue.push_back((row, 0));
            }
        }
        while let Some((row, col)) = queue.pop_front() {
            if col == width - 1 {
                return steps[row][col];
            }
            for (r, c) in [
                (row.wrapping_sub(1), col),
                (row + 1, col),
                (row, col.wrapping_sub(1)),
                (row, col + 1),
            ] {
                if r < height && c < width && map[r][c] == FLOOR && steps[r][c] == UNREACHABLE {
                    steps[r][c] = steps[row][col] + 1;
                    queue.push_back((r, c));
                }
            }
        }
        panic!("no way across");
    }

    fn sample() -> Option<Input> {
        std::fs::read_to_string(crate::input_path(DAY, Sample))
            .ok()
            .map(|text| parse(&text))
    }

    #[test]
    fn example_without_expanding() {
        let Some(input) = sample() else { return };
        assert_eq!(fewest_steps(&input, 0), 40);
        assert_eq!(brute_force(&input, 0), 40);
    }

    #[test]
    fn example_door_tables_match_brute_force() {
        let Some(input) = sample() else { return };
        for expansions in 0..=2 {
            assert_eq!(
                fewest_steps(&input, expansions),
                brute_force(&input, expansions),
                "{expansions} expansions"
            );
        }
    }

    #[test]
    fn real_door_tables_match_brute_force() {
        let Some(text) = crate::read_input(DAY, Real) else {
            return;
        };
        let input = parse(&text);
        assert_eq!(fewest_steps(&input, 0), brute_force(&input, 0));
    }

    #[test]
    fn mundane_room_doors() {
        // The example's room "T" in mundane mode.
        let layout: Vec<Vec<u8>> = ["##.##", "##..#", "..#..", "#...#", "##.##"]
            .iter()
            .map(|r| r.as_bytes().to_vec())
            .collect();
        let table = mundane_table(&layout);
        assert_eq!(table[UP][RIGHT], 4);
        assert_eq!(table[LEFT][DOWN], 4);
        assert_eq!(table[LEFT][RIGHT], 6);
        assert_eq!(table[RIGHT][LEFT], 6);
        assert_eq!(table[ANY_LEFT][ANY_RIGHT], 6);
    }

    #[test]
    fn walled_off_door_is_unreachable() {
        // The example's room "9": its top and bottom doors lead nowhere.
        let layout: Vec<Vec<u8>> = ["##.##", "###.#", "..#..", "#.###", "##.##"]
            .iter()
            .map(|r| r.as_bytes().to_vec())
            .collect();
        let table = mundane_table(&layout);
        assert_eq!(table[UP][DOWN], UNREACHABLE);
        assert_eq!(table[LEFT][RIGHT], UNREACHABLE);
        assert_eq!(table[ANY_LEFT][ANY_RIGHT], UNREACHABLE);
    }
}
