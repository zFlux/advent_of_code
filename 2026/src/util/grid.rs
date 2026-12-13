//! A fixed-size 2D grid indexed by `Point`.

use std::fmt;
use std::ops::{Index, IndexMut};

use super::Point;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<T>,
}

impl Grid<u8> {
    /// Parses a block of text into a grid of bytes, one row per line.
    pub fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input
            .lines()
            .map(str::as_bytes)
            .filter(|l| !l.is_empty())
            .collect();
        let width = rows.first().map_or(0, |r| r.len());
        assert!(
            rows.iter().all(|r| r.len() == width),
            "grid rows have different lengths"
        );
        Grid {
            width,
            height: rows.len(),
            cells: rows.concat(),
        }
    }
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        Grid {
            width,
            height,
            cells: vec![fill; width * height],
        }
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width && (p.y as usize) < self.height
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.offset(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.contains(p) {
            let i = self.offset(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// Every point in the grid, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (w, h) = (self.width as i64, self.height as i64);
        (0..h).flat_map(move |y| (0..w).map(move |x| Point::new(x, y)))
    }

    /// Every point with its value, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(&self.cells)
    }

    /// The first point holding `value`.
    pub fn find(&self, value: &T) -> Option<Point>
    where
        T: PartialEq,
    {
        self.iter().find(|(_, v)| *v == value).map(|(p, _)| p)
    }

    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    fn offset(&self, p: Point) -> usize {
        p.y as usize * self.width + p.x as usize
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        assert!(
            self.contains(p),
            "{p:?} is outside the {}x{} grid",
            self.width,
            self.height
        );
        &self.cells[self.offset(p)]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        assert!(
            self.contains(p),
            "{p:?} is outside the {}x{} grid",
            self.width,
            self.height
        );
        let i = self.offset(p);
        &mut self.cells[i]
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(self.width.max(1)) {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_index_and_find() {
        let mut g = Grid::parse("#.#\n.S.\n");
        assert_eq!((g.width, g.height), (3, 2));
        assert_eq!(g[Point::new(2, 0)], b'#');
        assert_eq!(g.find(&b'S'), Some(Point::new(1, 1)));
        assert_eq!(g.get(Point::new(3, 0)), None);
        assert_eq!(g.get(Point::new(-1, 0)), None);
        g[Point::new(0, 1)] = b'X';
        assert_eq!(g.to_string(), "#.#\nXS.\n");
        assert_eq!(g.map(|&c| c == b'#').iter().filter(|(_, v)| **v).count(), 2);
    }
}
