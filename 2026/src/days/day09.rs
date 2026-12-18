//! Day 9. Puzzle text: puzzles/day09.md (after solving part 1, re-run `scripts/fetch 9` to get part 2).

use crate::util::{Grid, Point};

const DAMAGED: u8 = b'.';
const OBSTRUCTION: u8 = b'#';

/// Directions as bits, in the same order as `Point::ORTHOGONAL`.
const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

/// Each trace and the two directions it connects to.
const TRACES: [(u8, u8); 6] = [
    (b'|', UP | DOWN),
    (b'-', LEFT | RIGHT),
    (b'F', DOWN | RIGHT),
    (b'7', DOWN | LEFT),
    (b'L', UP | RIGHT),
    (b'J', UP | LEFT),
];

/// The mainboard: `#` obstruction, `.` damaged trace, anything else a known trace.
pub type Input = Grid<u8>;

pub fn parse(input: &str) -> Input {
    Grid::parse(input)
}

/// Total print time of the known and deduced traces.
pub fn part_one(board: &Input) -> u64 {
    print_time(&repair(board))
}

/// Total print time once every trace is repaired into one closed loop.
pub fn part_two(board: &Input) -> u64 {
    print_time(&repair_into_loop(board))
}

/// Part 1: deduce every damaged trace that can only be one shape.
fn repair(board: &Input) -> Input {
    let mut repair = Repair::new(board);
    repair.deduce_all();
    repair.board
}

/// Part 2: part 1's deductions plus "never close a small loop", until nothing changes.
/// These two rules are enough to fix every tile; if they weren't, the asserts below
/// would say so and we'd need to add guessing.
fn repair_into_loop(board: &Input) -> Input {
    let mut repair = Repair::new(board);
    loop {
        repair.deduce_all();
        if !repair.rule_out_small_loops() {
            break;
        }
    }
    let left = repair.board.iter().filter(|&(_, &t)| t == DAMAGED).count();
    assert_eq!(left, 0, "{left} damaged traces could not be deduced");
    // Every tile has exactly two connections, so one connected group is one loop.
    let any_trace = repair
        .board
        .points()
        .find(|&p| repair.board[p] != OBSTRUCTION)
        .unwrap();
    assert_eq!(
        repair.chain_size(any_trace),
        repair.traces,
        "traces form more than one loop"
    );
    repair.board
}

/// The board being repaired, plus what's needed to deduce more of it.
struct Repair {
    board: Grid<u8>,
    /// Directions ruled out for a damaged tile by the small-loop rule.
    blocked: Grid<u8>,
    /// Groups of known traces connected to each other (union-find over tile indices).
    parent: Vec<usize>,
    size: Vec<usize>,
    /// Number of non-obstruction tiles: the full loop's length.
    traces: usize,
    todo: Vec<Point>,
}

impl Repair {
    fn new(board: &Input) -> Self {
        let cells = board.width * board.height;
        let mut repair = Repair {
            board: board.clone(),
            blocked: Grid::new(board.width, board.height, 0),
            parent: (0..cells).collect(),
            size: vec![1; cells],
            traces: board.iter().filter(|&(_, &t)| t != OBSTRUCTION).count(),
            todo: board.points().filter(|&p| board[p] == DAMAGED).collect(),
        };
        for tile in board.points() {
            repair.join_connected_neighbours(tile);
        }
        repair
    }

    /// Part 1's rule: place every trace that can only be one shape. Placing a trace can
    /// force its damaged neighbours, so they go back on the to-do stack. Deductions only
    /// ever rule shapes out, so the order they happen in doesn't matter.
    fn deduce_all(&mut self) {
        while let Some(tile) = self.todo.pop() {
            if self.board[tile] != DAMAGED {
                continue;
            }
            if let Some(trace) = self.deduce(tile) {
                self.board[tile] = trace;
                self.join_connected_neighbours(tile);
                self.recheck_neighbours(tile);
            }
        }
    }

    /// The only shape the damaged trace at `tile` can be, if there is just one.
    ///
    /// Each direction is a must (the neighbour connects back), a maybe (the neighbour is
    /// damaged too, and not ruled out) or a can't (edge, obstruction, a trace facing away,
    /// or blocked). Two musts, or exactly two musts-or-maybes, fix the shape.
    fn deduce(&self, tile: Point) -> Option<u8> {
        let (must, maybe) = self.options(tile);
        assert!(
            must.count_ones() <= 2,
            "more than two traces connect to {tile:?}"
        );
        assert!(
            (must | maybe).count_ones() >= 2,
            "no shape fits at {tile:?}"
        );
        if must.count_ones() == 2 {
            Some(trace_for(must))
        } else if (must | maybe).count_ones() == 2 {
            Some(trace_for(must | maybe))
        } else {
            None
        }
    }

    /// The must and maybe directions of a damaged tile, as bits.
    fn options(&self, tile: Point) -> (u8, u8) {
        let mut must = 0;
        let mut maybe = 0;
        for (i, direction) in Point::ORTHOGONAL.into_iter().enumerate() {
            let bit = 1 << i;
            match self.board.get(tile + direction) {
                Some(&DAMAGED) if self.blocked[tile] & bit == 0 => maybe |= bit,
                Some(&neighbour) if connections(neighbour) & opposite(bit) != 0 => must |= bit,
                _ => {}
            }
        }
        (must, maybe)
    }

    /// The small-loop rule: two damaged neighbours that are the two loose ends of the
    /// same chain can't connect to each other, or they'd close a loop that leaves
    /// tiles out (unless that loop would hold every tile). Returns whether it ruled
    /// anything out.
    fn rule_out_small_loops(&mut self) -> bool {
        let mut ruled_out = false;
        for tile in self.board.points() {
            let Some(chain) = self.loose_end_of(tile) else {
                continue;
            };
            for (i, direction) in [(1, Point::RIGHT), (2, Point::DOWN)] {
                let bit = 1 << i;
                let neighbour = tile + direction;
                if self.blocked[tile] & bit != 0 || self.loose_end_of(neighbour) != Some(chain) {
                    continue;
                }
                if self.size[chain] + 2 < self.traces {
                    self.blocked[tile] |= bit;
                    self.blocked[neighbour] |= opposite(bit);
                    self.todo.extend([tile, neighbour]);
                    ruled_out = true;
                }
            }
        }
        ruled_out
    }

    /// If `tile` is a damaged trace with exactly one known trace connecting into it,
    /// it's the loose end of that trace's chain: return the chain.
    fn loose_end_of(&mut self, tile: Point) -> Option<usize> {
        if self.board.get(tile) != Some(&DAMAGED) {
            return None;
        }
        let (must, _) = self.options(tile);
        if must.count_ones() != 1 {
            return None;
        }
        let i = must.trailing_zeros() as usize;
        let into = tile + Point::ORTHOGONAL[i];
        Some(self.find(self.index(into)))
    }

    /// Joins `tile`'s chain with every known trace it connects to.
    fn join_connected_neighbours(&mut self, tile: Point) {
        let joins = connections(self.board[tile]);
        for (i, direction) in Point::ORTHOGONAL.into_iter().enumerate() {
            let bit = 1 << i;
            let neighbour = tile + direction;
            if joins & bit == 0 || self.board.get(neighbour) == Some(&DAMAGED) {
                continue;
            }
            let back = self.board.get(neighbour).map_or(0, |&n| connections(n));
            assert!(
                back & opposite(bit) != 0,
                "{tile:?} connects to a tile that doesn't connect back"
            );
            self.union(self.index(tile), self.index(neighbour));
        }
    }

    fn recheck_neighbours(&mut self, tile: Point) {
        for neighbour in tile.neighbors4() {
            if self.board.get(neighbour) == Some(&DAMAGED) {
                self.todo.push(neighbour);
            }
        }
    }

    fn chain_size(&mut self, tile: Point) -> usize {
        let root = self.find(self.index(tile));
        self.size[root]
    }

    fn index(&self, p: Point) -> usize {
        p.y as usize * self.board.width + p.x as usize
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a == b {
            return;
        }
        let (big, small) = if self.size[a] >= self.size[b] {
            (a, b)
        } else {
            (b, a)
        };
        self.parent[small] = big;
        self.size[big] += self.size[small];
    }
}

/// The direction bit pointing the other way.
fn opposite(bit: u8) -> u8 {
    bit.rotate_left(2) & 0b1111 | bit >> 2
}

/// The directions a tile connects to; none for obstructions and damaged traces.
fn connections(tile: u8) -> u8 {
    TRACES
        .iter()
        .find(|&&(t, _)| t == tile)
        .map_or(0, |&(_, c)| c)
}

fn trace_for(directions: u8) -> u8 {
    TRACES.iter().find(|&&(_, c)| c == directions).unwrap().0
}

fn base_print_time(tile: u8) -> u64 {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

/// Each trace's base time times its position factor: 1 + row + 1000 * column.
fn print_time(board: &Input) -> u64 {
    board
        .iter()
        .map(|(p, &tile)| base_print_time(tile) * (1 + p.y as u64 + 1000 * p.x as u64))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 9;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("290521");
    const PART_ONE: Option<&str> = Some("8088006628");
    const PART_TWO_SAMPLE: Option<&str> = Some("662985");
    const PART_TWO: Option<&str> = Some("8770222102");

    const LARGER_EXAMPLE: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n\
                                  .....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";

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
    fn opposite_directions() {
        assert_eq!(opposite(UP), DOWN);
        assert_eq!(opposite(DOWN), UP);
        assert_eq!(opposite(LEFT), RIGHT);
        assert_eq!(opposite(RIGHT), LEFT);
    }

    #[test]
    fn undamaged_ring() {
        let ring = parse("F-7\n|#|\nL-J\n");
        assert_eq!(part_one(&ring), 50104);
        assert_eq!(part_two(&ring), 50104);
    }

    #[test]
    fn first_deductions_of_the_example() {
        let repair = Repair::new(&parse("...#..\n......\nF...F.\nL..7..\n......\n...#..\n"));
        assert_eq!(repair.deduce(Point::new(0, 0)), Some(b'F')); // corner
        assert_eq!(repair.deduce(Point::new(2, 0)), Some(b'7')); // beside the obstruction
        assert_eq!(repair.deduce(Point::new(1, 0)), None); // not yet
    }

    #[test]
    fn larger_example() {
        let board = parse(LARGER_EXAMPLE);
        assert_eq!(part_one(&board), 1853455);
        assert_eq!(part_two(&board), 2663193);
    }

    #[test]
    fn small_loop_is_ruled_out() {
        // The two tiles under the `F7` are both loose ends of the same chain, so
        // joining them would close a 4-tile loop that leaves the other 8 out.
        let board = parse("....\n.F7.\n....\n");
        let mut repair = Repair::new(&board);
        assert!(repair.rule_out_small_loops());
        assert_ne!(repair.blocked[Point::new(1, 2)] & RIGHT, 0);
        assert_ne!(repair.blocked[Point::new(2, 2)] & LEFT, 0);
        assert_eq!(repair_into_loop(&board).to_string(), "F--7\n|F7|\nLJLJ\n");
    }

    #[test]
    fn closing_the_full_loop_is_allowed() {
        let board = parse("F..7\nL--J\n");
        assert_eq!(repair_into_loop(&board).to_string(), "F--7\nL--J\n");
    }

    /// `inputs/day09.examples.txt` (part 1) and `day09.examples2.txt` (part 2), both
    /// gitignored, hold pairs of boards from the puzzle text: damaged, then repaired.
    fn check_example_grids(file: &str, repair: fn(&Input) -> Input) {
        let path = crate::input_path(DAY, Sample).with_file_name(file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            eprintln!("day 9: {} missing, skipping", path.display());
            return;
        };
        let boards: Vec<&str> = text.split("\n\n").map(str::trim).collect();
        assert_eq!(boards.len(), 4, "expected 2 pairs of boards in {file}");
        for pair in boards.chunks(2) {
            let repaired = repair(&parse(pair[0])).to_string();
            assert_eq!(repaired.trim(), pair[1], "from:\n{}", pair[0]);
        }
    }

    #[test]
    fn deduces_exactly_the_example_grids() {
        check_example_grids("day09.examples.txt", repair);
    }

    #[test]
    fn repairs_exactly_the_example_loops() {
        check_example_grids("day09.examples2.txt", repair_into_loop);
    }
}
