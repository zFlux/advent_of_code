//! Day 10. Puzzle text: puzzles/day10.md (after solving part 1, re-run `scripts/fetch 10` to get part 2).

use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use crate::util::{Grid, Point};

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

/// Each region's map, separately.
pub type Input = Vec<Grid<u8>>;

pub fn parse(input: &str) -> Input {
    input
        .split("\n\n")
        .filter(|region| !region.trim().is_empty())
        .map(Grid::parse)
        .collect()
}

/// Product over regions of the fewest instructions to shelter every robot.
///
/// Every region in the example and the input is split into walled-off mazes with one
/// robot and one shelter each, so robots never meet: each robot just walks its own
/// shortest path, and a region's minimum is the sum of those.
pub fn part_one(regions: &Input) -> u64 {
    regions
        .iter()
        .map(|region| {
            region
                .points()
                .filter(|&p| region[p] == ROBOT)
                .map(|robot| steps_to_shelter(region, robot))
                .sum::<u64>()
        })
        .product()
}

/// Product over regions of the fewest broadcast instructions to shelter every robot.
pub fn part_two(regions: &Input) -> u64 {
    regions
        .iter()
        .map(|region| fewest_broadcasts(&mazes(region)))
        .product()
}

/// One robot's maze, with its tiles numbered 0.. so a position fits in a few bits.
struct Maze {
    /// Where the robot ends up from each tile after each instruction (itself if blocked).
    next: Vec<[u16; 4]>,
    start: u16,
    shelter: u16,
}

/// Each robot's walled-off maze. Asserts each maze holds one robot and one shelter, so
/// robots can never meet and only the shared instructions tie them together.
fn mazes(region: &Grid<u8>) -> Vec<Maze> {
    let robots: Vec<Point> = region.points().filter(|&p| region[p] == ROBOT).collect();
    robots
        .iter()
        .map(|&robot| {
            // Number the tiles the robot can reach, in BFS order (so the robot is 0).
            let mut number = HashMap::from([(robot, 0u16)]);
            let mut tiles = vec![robot];
            let mut i = 0;
            while let Some(&tile) = tiles.get(i) {
                i += 1;
                for next in tile.neighbors4() {
                    if region.get(next).is_some_and(|&t| t != CRYSTAL)
                        && !number.contains_key(&next)
                    {
                        number.insert(next, tiles.len() as u16);
                        tiles.push(next);
                    }
                }
            }
            let mut shelters = tiles.iter().filter(|&&t| region[t] == SHELTER);
            let shelter = number[shelters.next().expect("a robot with no shelter")];
            assert!(shelters.next().is_none(), "a maze with two shelters");
            let others = tiles.iter().filter(|&&t| region[t] == ROBOT).count();
            assert_eq!(others, 1, "a maze with more than one robot");
            let next = tiles
                .iter()
                .map(|&tile| {
                    Point::ORTHOGONAL.map(|d| *number.get(&(tile + d)).unwrap_or(&number[&tile]))
                })
                .collect();
            Maze {
                next,
                start: 0,
                shelter,
            }
        })
        .collect()
}

/// A* over every robot's position at once, packed into one u64. The lower bound on
/// instructions left is the largest exact answer for any pair of robots on its own
/// (a pattern database): any plan that shelters everyone shelters each pair too.
fn fewest_broadcasts(mazes: &[Maze]) -> u64 {
    let bits = (usize::BITS
        - (mazes.iter().map(|m| m.next.len()).max().unwrap() - 1)
            .max(1)
            .leading_zeros()) as usize;
    assert!(
        bits * mazes.len() <= 64,
        "too many robots to pack into a u64"
    );
    let mask = (1u64 << bits) - 1;
    let pack = |positions: &mut dyn Iterator<Item = u16>| {
        positions
            .enumerate()
            .fold(0u64, |state, (i, p)| state | (p as u64) << (i * bits))
    };
    let position = |state: u64, i: usize| (state >> (i * bits) & mask) as usize;

    let groups: Vec<Vec<usize>> = if mazes.len() == 1 {
        vec![vec![0]]
    } else {
        (0..mazes.len())
            .flat_map(|a| (a + 1..mazes.len()).map(move |b| vec![a, b]))
            .collect()
    };
    let tables: Vec<Vec<u32>> = groups
        .iter()
        .map(|g| exact_distances(&g.iter().map(|&i| &mazes[i]).collect::<Vec<_>>()))
        .collect();
    let lower_bound = |state: u64| {
        groups
            .iter()
            .zip(&tables)
            .map(|(group, table)| {
                table[group.iter().fold(0, |index, &i| {
                    index * mazes[i].next.len() + position(state, i)
                })]
            })
            .max()
            .unwrap()
    };

    let start = pack(&mut mazes.iter().map(|m| m.start));
    let goal = pack(&mut mazes.iter().map(|m| m.shelter));
    let mut best = HashMap::from([(start, 0u32)]);
    // Smallest (so far + bound) first; among ties, the one furthest along.
    let mut queue = BinaryHeap::from([(Reverse(lower_bound(start)), 0u32, start)]);
    while let Some((_, so_far, state)) = queue.pop() {
        if state == goal {
            return so_far as u64;
        }
        if best[&state] < so_far {
            continue; // a stale queue entry
        }
        for d in 0..4 {
            let next = pack(
                &mut mazes
                    .iter()
                    .enumerate()
                    .map(|(i, m)| m.next[position(state, i)][d]),
            );
            let bound = lower_bound(next);
            if bound == u32::MAX {
                continue; // some pair can never both reach shelter from here
            }
            if let Entry::Vacant(e) = best.entry(next) {
                e.insert(so_far + 1);
                queue.push((Reverse(so_far + 1 + bound), so_far + 1, next));
            } else if best[&next] > so_far + 1 {
                best.insert(next, so_far + 1);
                queue.push((Reverse(so_far + 1 + bound), so_far + 1, next));
            }
        }
    }
    panic!("the robots can never all be sheltered at once");
}

/// Exact fewest broadcasts to shelter just these robots, from every combination of
/// their positions (indexed with the first robot's tile as the most significant digit).
/// Breadth-first search backwards from the all-sheltered combination.
fn exact_distances(mazes: &[&Maze]) -> Vec<u32> {
    let sizes: Vec<usize> = mazes.iter().map(|m| m.next.len()).collect();
    let count: usize = sizes.iter().product();
    let index = |tiles: &mut dyn Iterator<Item = usize>| {
        tiles.zip(&sizes).fold(0, |acc, (t, &n)| acc * n + t)
    };
    let tiles_of = |mut state: usize| {
        let mut tiles = vec![0; sizes.len()];
        for (slot, &n) in tiles.iter_mut().zip(&sizes).rev() {
            *slot = state % n;
            state /= n;
        }
        tiles
    };
    // Reverse edges, packed: which combinations each combination can be reached from.
    let forward: Vec<[u32; 4]> = (0..count)
        .map(|state| {
            let tiles = tiles_of(state);
            std::array::from_fn(|d| {
                index(&mut tiles.iter().zip(mazes).map(|(&t, m)| m.next[t][d] as usize)) as u32
            })
        })
        .collect();
    let mut starts = vec![0u32; count + 1];
    for edges in &forward {
        for &to in edges {
            starts[to as usize + 1] += 1;
        }
    }
    for i in 0..count {
        starts[i + 1] += starts[i];
    }
    let mut from = vec![0u32; starts[count] as usize];
    let mut filled = starts.clone();
    for (state, edges) in forward.iter().enumerate() {
        for &to in edges {
            from[filled[to as usize] as usize] = state as u32;
            filled[to as usize] += 1;
        }
    }

    let goal = index(&mut mazes.iter().map(|m| m.shelter as usize));
    let mut distance = vec![u32::MAX; count];
    distance[goal] = 0;
    let mut queue = VecDeque::from([goal]);
    while let Some(state) = queue.pop_front() {
        for &before in &from[starts[state] as usize..starts[state + 1] as usize] {
            if distance[before as usize] == u32::MAX {
                distance[before as usize] = distance[state] + 1;
                queue.push_back(before as usize);
            }
        }
    }
    distance
}

/// Breadth-first search from `robot` to the nearest shelter it can reach.
fn steps_to_shelter(region: &Grid<u8>, robot: Point) -> u64 {
    let mut steps = region.map(|_| None::<u64>);
    steps[robot] = Some(0);
    let mut queue = VecDeque::from([robot]);
    while let Some(tile) = queue.pop_front() {
        let here = steps[tile].unwrap();
        if region[tile] == SHELTER {
            return here;
        }
        for next in tile.neighbors4() {
            if region.get(next).is_some_and(|&t| t != CRYSTAL) && steps[next].is_none() {
                steps[next] = Some(here + 1);
                queue.push_back(next);
            }
        }
    }
    panic!("robot at {robot:?} can't reach a shelter");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 10;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("48384");
    const PART_ONE: Option<&str> = Some("30594170880");
    const PART_TWO_SAMPLE: Option<&str> = Some("11424");
    const PART_TWO: Option<&str> = Some("594958000");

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
    fn first_example_region_robots() {
        let region = Grid::parse(
            "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n\
             #...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n\
             ###################\n",
        );
        let steps: Vec<u64> = [1, 7, 13]
            .map(|x| steps_to_shelter(&region, Point::new(x, 1)))
            .to_vec();
        assert_eq!(steps, [8, 8, 12]);
        assert_eq!(part_one(&vec![region]), 28);
    }

    /// Plain breadth-first search over every robot's position: slow, but obviously right.
    fn fewest_broadcasts_by_bfs(mazes: &[Maze]) -> u64 {
        let start: Vec<u16> = mazes.iter().map(|m| m.start).collect();
        let mut seen = HashMap::from([(start.clone(), 0u64)]);
        let mut queue = VecDeque::from([start]);
        while let Some(state) = queue.pop_front() {
            if state.iter().zip(mazes).all(|(&p, m)| p == m.shelter) {
                return seen[&state];
            }
            for d in 0..4 {
                let next: Vec<u16> = state
                    .iter()
                    .zip(mazes)
                    .map(|(&p, m)| m.next[p as usize][d])
                    .collect();
                if !seen.contains_key(&next) {
                    seen.insert(next.clone(), seen[&state] + 1);
                    queue.push_back(next);
                }
            }
        }
        panic!("unreachable");
    }

    #[test]
    fn each_example_region() {
        let regions =
            parse(&std::fs::read_to_string(crate::input_path(DAY, Sample)).unwrap_or_default());
        if regions.is_empty() {
            return;
        }
        let fewest: Vec<u64> = regions
            .iter()
            .map(|r| fewest_broadcasts(&mazes(r)))
            .collect();
        assert_eq!(fewest, [21, 16, 34]);
        let by_bfs: Vec<u64> = regions
            .iter()
            .map(|r| fewest_broadcasts_by_bfs(&mazes(r)))
            .collect();
        assert_eq!(by_bfs, [21, 16, 34]);
    }

    #[test]
    fn three_corridors() {
        // A and C need RRR, B needs DDD: they can't share moves with B, so 6.
        let region = Grid::parse(
            "#######\n#@..S##\n#######\n#@#####\n#.#####\n#.#####\n#S#####\n\
             #######\n#@..S##\n#######\n",
        );
        let mazes = mazes(&region);
        assert_eq!(mazes.len(), 3);
        let pairs = exact_distances(&[&mazes[0], &mazes[1]]);
        assert_eq!(pairs[0], 6); // both at their starts
        assert_eq!(fewest_broadcasts(&mazes), 6);
    }

    #[test]
    fn a_single_robot_walks_its_shortest_path() {
        let region = Grid::parse("#####\n#@..#\n##.##\n##S##\n#####\n");
        assert_eq!(fewest_broadcasts(&mazes(&region)), 3);
    }
}
