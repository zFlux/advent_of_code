//! A 2D point or direction. `y` grows downward, matching how puzzle grids are printed.

use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const ORIGIN: Point = Point::new(0, 0);
    pub const UP: Point = Point::new(0, -1);
    pub const DOWN: Point = Point::new(0, 1);
    pub const LEFT: Point = Point::new(-1, 0);
    pub const RIGHT: Point = Point::new(1, 0);

    /// Up, right, down, left (clockwise).
    pub const ORTHOGONAL: [Point; 4] = [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];
    /// All eight directions, clockwise from up.
    pub const ALL_DIRECTIONS: [Point; 8] = [
        Point::new(0, -1),
        Point::new(1, -1),
        Point::new(1, 0),
        Point::new(1, 1),
        Point::new(0, 1),
        Point::new(-1, 1),
        Point::new(-1, 0),
        Point::new(-1, -1),
    ];

    pub const fn new(x: i64, y: i64) -> Self {
        Point { x, y }
    }

    pub fn neighbors4(self) -> impl Iterator<Item = Point> {
        Self::ORTHOGONAL.into_iter().map(move |d| self + d)
    }

    pub fn neighbors8(self) -> impl Iterator<Item = Point> {
        Self::ALL_DIRECTIONS.into_iter().map(move |d| self + d)
    }

    pub fn manhattan(self, other: Point) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// Rotates a direction 90° clockwise, as seen on screen.
    pub fn turn_right(self) -> Point {
        Point::new(-self.y, self.x)
    }

    /// Rotates a direction 90° counterclockwise, as seen on screen.
    pub fn turn_left(self) -> Point {
        Point::new(self.y, -self.x)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<i64> for Point {
    type Output = Point;
    fn mul(self, k: i64) -> Point {
        Point::new(self.x * k, self.y * k)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, o: Point) {
        *self = *self + o;
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, o: Point) {
        *self = *self - o;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning() {
        assert_eq!(Point::UP.turn_right(), Point::RIGHT);
        assert_eq!(Point::RIGHT.turn_right(), Point::DOWN);
        assert_eq!(Point::UP.turn_left(), Point::LEFT);
    }

    #[test]
    fn neighbors_and_distance() {
        let p = Point::new(2, 3);
        assert_eq!(p.neighbors4().count(), 4);
        assert!(
            p.neighbors8()
                .all(|n| n != p && (n - p).x.abs() <= 1 && (n - p).y.abs() <= 1)
        );
        assert_eq!(p.manhattan(Point::ORIGIN), 5);
    }
}
