//! Day 7. Puzzle text: puzzles/day07.md (after solving part 1, re-run `scripts/fetch 7` to get part 2).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::{Add, Div, Mul, Sub};

use crate::util::Point;

/// One way of locating a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rule {
    /// `X is at 123,456`
    At(Point),
    /// `Y is -2,+8 from X`: the offset, then the place it's measured from.
    From(Point, String),
    /// `Z is between X and Y`
    Between(String, String),
}

impl Rule {
    /// The places this rule needs to know first.
    fn needs(&self) -> Vec<&str> {
        match self {
            Rule::At(_) => vec![],
            Rule::From(_, place) => vec![place],
            Rule::Between(a, b) => vec![a, b],
        }
    }
}

/// Each place's name mapped to every rule given for it, in the order they appear. A name can
/// have several rules, of which at most one can actually be worked out.
pub type Input = HashMap<String, Vec<Rule>>;

pub fn parse(input: &str) -> Input {
    let mut rules: Input = HashMap::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        let (name, rest) = line
            .trim()
            .split_once(" is ")
            .expect("a line like `X is ...`");
        let rule = if let Some(coords) = rest.strip_prefix("at ") {
            Rule::At(parse_pair(coords))
        } else if let Some(places) = rest.strip_prefix("between ") {
            let (a, b) = places.split_once(" and ").expect("`between X and Y`");
            Rule::Between(a.to_owned(), b.to_owned())
        } else {
            let (offset, place) = rest.split_once(" from ").expect("`dx,dy from X`");
            Rule::From(parse_pair(offset), place.to_owned())
        };
        rules.entry(name.to_owned()).or_default().push(rule);
    }
    rules
}

/// Reads `123,456` or `-2,+8` as a point.
fn parse_pair(text: &str) -> Point {
    let (x, y) = text.split_once(',').expect("a pair like 1,2");
    Point::new(x.parse().expect("a number"), y.parse().expect("a number"))
}

/// The coordinates of the SHOVEL, as "x,y".
pub fn part_one(rules: &Input) -> String {
    let shovel = locate(rules, "SHOVEL").expect("the SHOVEL can't be located");
    format!("{},{}", shovel.x, shovel.y)
}

/// Works out where `target` is, or `None` if every way of locating it hits a dead end.
///
/// A to-do stack of names, starting with `target`. Each time round, look at the name on top
/// and its first remaining rule:
/// - no rules left (or never defined): the name is dead, so take it off the stack
/// - `at`: the name is solved, so take it off the stack
/// - something the rule needs is dead: remove the rule, so the next look tries the next one
/// - everything the rule needs is solved: work out the value and replace the name's rules
///   with a single `at` rule holding it, so it's never worked out twice
/// - otherwise: push the first unsolved name the rule needs
///
/// Only one needed name is pushed at a time, so the stack is always a chain of "A needs B
/// needs C...". A name that's already on the stack being needed again therefore means a
/// cycle, which would loop forever, so that stops with an error instead.
fn locate(rules: &Input, target: &str) -> Option<Point> {
    let mut rules = rules.clone(); // rules get removed and replaced as we go
    let mut stack = vec![target.to_owned()];
    let mut on_stack = HashSet::from([target.to_owned()]);

    while let Some(name) = stack.last().cloned() {
        let Some(rule) = rules.get(&name).and_then(|r| r.first()).cloned() else {
            on_stack.remove(&name); // dead: no rules left
            stack.pop();
            continue;
        };
        if let Rule::At(_) = rule {
            on_stack.remove(&name); // solved
            stack.pop();
            continue;
        }

        let needs = rule.needs();
        if needs.iter().any(|&place| is_dead(&rules, place)) {
            rules.get_mut(&name).unwrap().remove(0); // this rule can never work
        } else if let Some(&unsolved) = needs.iter().find(|&&place| solved(&rules, place).is_none())
        {
            assert!(
                on_stack.insert(unsolved.to_owned()),
                "{unsolved} depends on itself: {stack:?}"
            );
            stack.push(unsolved.to_owned());
        } else {
            let value = match &rule {
                Rule::At(_) => unreachable!(),
                Rule::From(offset, place) => solved(&rules, place).unwrap() + *offset,
                Rule::Between(a, b) => {
                    halfway(solved(&rules, a).unwrap(), solved(&rules, b).unwrap())
                }
            };
            rules.insert(name.clone(), vec![Rule::At(value)]);
            on_stack.remove(&name);
            stack.pop();
        }
    }
    solved(&rules, target)
}

/// A name is dead when it has no rules left, or never had any.
fn is_dead(rules: &Input, name: &str) -> bool {
    rules.get(name).is_none_or(|r| r.is_empty())
}

/// A name's coordinates, if it has been worked out (its first rule is `at`).
fn solved(rules: &Input, name: &str) -> Option<Point> {
    match rules.get(name).and_then(|r| r.first()) {
        Some(Rule::At(p)) => Some(*p),
        _ => None,
    }
}

/// The point exactly halfway between `a` and `b`. Stops with an error rather than rounding if
/// that isn't a whole-number point.
fn halfway(a: Point, b: Point) -> Point {
    let sum = a + b;
    assert!(
        sum.x % 2 == 0 && sum.y % 2 == 0,
        "halfway between {a:?} and {b:?} isn't whole"
    );
    Point::new(sum.x / 2, sum.y / 2)
}

/// The coordinates of the place named X, as "x,y".
pub fn part_two(rules: &Input) -> String {
    let x = solve_by_equations(rules, "X").expect("the rules don't determine X");
    format!("{},{}", x.x, x.y)
}

/// Works out where `target` is by treating every rule as a linear equation and solving them
/// all together (Gaussian elimination), or `None` if the rules don't pin it down.
///
/// Unlike `locate`, this can combine rules that each have several unknowns: eliminating a
/// place substitutes an expression for it into every other equation, not just a number.
///
/// Every place gets a column. Every rule becomes a row with the unknowns on the left and the
/// numbers on the right (one right-hand side for x and one for y; the left sides are the
/// same for both):
/// - `X is at a,b`          X = (a, b)
/// - `X is dx,dy from Y`    X - Y = (dx, dy)
/// - `Z is between X and Y` 2Z - X - Y = 0
///
/// Then for each place in turn: take a row containing it, divide so its coefficient is 1, and
/// subtract multiples of that row from every other row containing the place, which removes the
/// place from them. A row left as `0 = 0` was redundant and is dropped; `0 = number` means the
/// rules contradict each other. At the end, the target is determined if its row has no other
/// places left in it, and its right-hand sides are then its coordinates.
fn solve_by_equations(rules: &Input, target: &str) -> Option<Point> {
    // Number every place, in name order so the work is the same every run.
    let mut names: Vec<&str> = rules
        .iter()
        .flat_map(|(name, rules)| {
            std::iter::once(name.as_str()).chain(rules.iter().flat_map(Rule::needs))
        })
        .collect();
    names.sort();
    names.dedup();
    let column: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();

    let mut unsolved: Vec<Equation> = Vec::new();
    for (name, rules) in rules {
        let place = column[name.as_str()];
        for rule in rules {
            unsolved.push(match rule {
                Rule::At(p) => Equation::new(&[(place, 1)], *p),
                Rule::From(offset, other) => {
                    Equation::new(&[(place, 1), (column[other.as_str()], -1)], *offset)
                }
                Rule::Between(a, b) => Equation::new(
                    &[
                        (place, 2),
                        (column[a.as_str()], -1),
                        (column[b.as_str()], -1),
                    ],
                    Point::ORIGIN,
                ),
            });
        }
    }

    // Each solved row has a coefficient of 1 for its own place and none for any other place
    // that has been eliminated.
    let mut solved: HashMap<usize, Equation> = HashMap::new();
    for place in 0..names.len() {
        let Some(row) = unsolved.iter().position(|eq| eq.terms.contains_key(&place)) else {
            continue; // nothing mentions this place any more, so it can't be pinned down
        };
        let mut pivot = unsolved.swap_remove(row);
        pivot.divide_by(pivot.terms[&place]);

        for eq in unsolved.iter_mut().chain(solved.values_mut()) {
            if let Some(&coefficient) = eq.terms.get(&place) {
                eq.subtract(&pivot, coefficient); // substitute the place away
            }
        }
        unsolved.retain(|eq| {
            if !eq.terms.is_empty() {
                return true;
            }
            assert!(
                eq.rhs.iter().all(|v| v.is_zero()),
                "the rules contradict each other"
            );
            false // 0 = 0: redundant
        });
        solved.insert(place, pivot);
    }

    let row = solved.get(column.get(target)?)?;
    if row.terms.len() > 1 {
        return None; // still depends on places nothing pins down
    }
    let [x, y] = row
        .rhs
        .map(|v| v.to_whole().expect("a coordinate came out as a fraction"));
    Some(Point::new(x, y))
}

/// One linear equation: the sum of coefficient × place on the left, and the right-hand side
/// for x and for y.
#[derive(Clone, Debug)]
struct Equation {
    terms: BTreeMap<usize, Fraction>,
    rhs: [Fraction; 2],
}

impl Equation {
    fn new(terms: &[(usize, i64)], rhs: Point) -> Self {
        let mut equation = Equation {
            terms: BTreeMap::new(),
            rhs: [Fraction::whole(rhs.x), Fraction::whole(rhs.y)],
        };
        for &(place, coefficient) in terms {
            equation.add_term(place, Fraction::whole(coefficient));
        }
        equation
    }

    /// Adds `coefficient × place` to the left side, dropping the place if it cancels out.
    fn add_term(&mut self, place: usize, coefficient: Fraction) {
        let total = *self.terms.get(&place).unwrap_or(&Fraction::ZERO) + coefficient;
        if total.is_zero() {
            self.terms.remove(&place);
        } else {
            self.terms.insert(place, total);
        }
    }

    fn divide_by(&mut self, divisor: Fraction) {
        for coefficient in self.terms.values_mut() {
            *coefficient = *coefficient / divisor;
        }
        self.rhs = self.rhs.map(|v| v / divisor);
    }

    /// This equation minus `factor` × `other`.
    fn subtract(&mut self, other: &Equation, factor: Fraction) {
        for (&place, &coefficient) in &other.terms {
            self.add_term(place, Fraction::ZERO - factor * coefficient);
        }
        for i in 0..2 {
            self.rhs[i] = self.rhs[i] - factor * other.rhs[i];
        }
    }
}

/// An exact fraction, so elimination never rounds. Always stored in lowest terms with a
/// positive denominator. Arithmetic stops with an error rather than overflowing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fraction {
    num: i128,
    den: i128,
}

impl Fraction {
    const ZERO: Fraction = Fraction { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "division by zero");
        let sign = den.signum();
        let divisor = gcd(num.abs(), den.abs());
        Fraction {
            num: sign * num / divisor,
            den: sign * den / divisor,
        }
    }

    fn whole(n: i64) -> Self {
        Fraction {
            num: n.into(),
            den: 1,
        }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn to_whole(self) -> Option<i64> {
        (self.den == 1).then(|| self.num.try_into().expect("coordinate out of range"))
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.max(1) } else { gcd(b, a % b) }
}

fn checked(value: Option<i128>) -> i128 {
    value.expect("fraction arithmetic overflowed")
}

impl Add for Fraction {
    type Output = Fraction;
    fn add(self, o: Fraction) -> Fraction {
        let num = checked(self.num.checked_mul(o.den)) + checked(o.num.checked_mul(self.den));
        Fraction::new(num, checked(self.den.checked_mul(o.den)))
    }
}

impl Sub for Fraction {
    type Output = Fraction;
    fn sub(self, o: Fraction) -> Fraction {
        self + Fraction {
            num: -o.num,
            den: o.den,
        }
    }
}

impl Mul for Fraction {
    type Output = Fraction;
    fn mul(self, o: Fraction) -> Fraction {
        Fraction::new(
            checked(self.num.checked_mul(o.num)),
            checked(self.den.checked_mul(o.den)),
        )
    }
}

impl Div for Fraction {
    type Output = Fraction;
    fn div(self, o: Fraction) -> Fraction {
        Fraction::new(
            checked(self.num.checked_mul(o.den)),
            checked(self.den.checked_mul(o.num)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Source::*, check};

    const DAY: u8 = 7;

    // Fill these in as you solve each part. A test with `None` is skipped.
    const PART_ONE_SAMPLE: Option<&str> = Some("10185,13797");
    const PART_ONE: Option<&str> = Some("15794,14080");
    const PART_TWO_SAMPLE: Option<&str> = None;
    const PART_TWO: Option<&str> = Some("11968,14206");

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
    fn dead_rule_is_skipped_for_the_next_one() {
        // X's first rule needs Q, which is never defined; its second rule works.
        let rules = parse("X is between A and Q\nX is +1,+1 from A\nA is at 10,20\n");
        assert_eq!(locate(&rules, "X"), Some(Point::new(11, 21)));
    }

    #[test]
    fn nothing_works_gives_none() {
        let rules = parse("X is +1,+1 from Q\nX is between Q and R\n");
        assert_eq!(locate(&rules, "X"), None);
    }

    #[test]
    fn shared_dependency_is_not_a_cycle() {
        // Both of X's inputs depend on A; A is needed twice but nothing depends on itself.
        let rules = parse("X is between A and B\nB is +4,+6 from A\nA is at 0,0\n");
        assert_eq!(locate(&rules, "X"), Some(Point::new(2, 3)));
    }

    #[test]
    #[should_panic(expected = "depends on itself")]
    fn cycle_is_an_error() {
        locate(&parse("X is +1,+0 from Y\nY is +1,+0 from X\n"), "X");
    }

    #[test]
    #[should_panic(expected = "isn't whole")]
    fn half_coordinate_is_an_error() {
        locate(
            &parse("X is between A and B\nA is at 0,0\nB is at 1,0\n"),
            "X",
        );
    }

    /// The worked example from our discussion: neither rule about Q and R can be used alone,
    /// but together they fix Q = 8 and R = 12. Part 1's method can't find R; this can.
    #[test]
    fn combining_rules_finds_what_part_one_cannot() {
        let rules = parse("P is at 10,0\nP is between Q and R\nR is +4,+0 from Q\n");
        assert_eq!(locate(&rules, "R"), None);
        assert_eq!(solve_by_equations(&rules, "Q"), Some(Point::new(8, 0)));
        assert_eq!(solve_by_equations(&rules, "R"), Some(Point::new(12, 0)));
    }

    #[test]
    fn undetermined_place_gives_none() {
        // S is only fixed relative to T, and nothing fixes T.
        let rules = parse("S is +3,+0 from T\nA is at 1,1\n");
        assert_eq!(solve_by_equations(&rules, "S"), None);
        assert_eq!(solve_by_equations(&rules, "A"), Some(Point::new(1, 1)));
    }

    #[test]
    fn redundant_rules_are_fine() {
        // B is given twice, consistently.
        let rules = parse("A is at 0,0\nB is +2,+2 from A\nB is at 2,2\n");
        assert_eq!(solve_by_equations(&rules, "B"), Some(Point::new(2, 2)));
    }

    #[test]
    #[should_panic(expected = "contradict")]
    fn contradictory_rules_are_an_error() {
        solve_by_equations(&parse("A is at 0,0\nA is at 1,0\n"), "A");
    }

    /// Solving all the equations together must agree with part 1's method wherever part 1
    /// finds an answer: the example's SHOVEL and the real input's SHOVEL.
    #[test]
    fn equations_agree_with_part_one() {
        for source in [Sample, Real] {
            let Some(text) = crate::read_input(DAY, source) else {
                eprintln!("day 7 {source:?}: input missing, skipping");
                continue;
            };
            let rules = parse(&text);
            assert_eq!(
                solve_by_equations(&rules, "SHOVEL"),
                locate(&rules, "SHOVEL")
            );
        }
    }
}
