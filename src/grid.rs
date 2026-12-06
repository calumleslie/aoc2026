use crate::vec2d::*;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Write;
use std::ops::Index;
use std::ops::IndexMut;

/// A dense 2D grid containing some element at each point. Coordinate
/// system starts from top-left at (0, 0)
/// We seem to need one of these every year
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    pub bounds: Bounds2D,
    content: Vec<T>,
}

impl<T> Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    pub fn from_parts(width: usize, height: usize, content: Vec<T>) -> Self {
        assert_eq!(
            content.len(),
            width * height,
            "incorrect content length for {width}x{height} grid"
        );

        let max_bound = Vec2D::new(width.try_into().unwrap(), height.try_into().unwrap());

        Grid {
            bounds: Bounds2D::from_origin(max_bound),
            content,
        }
    }

    #[cfg(test)]
    pub fn new(width: usize, height: usize, value: T) -> Self {
        let elements = width.strict_mul(height);

        Grid::from_parts(width, height, Vec::from_fn(elements, |_| value))
    }

    pub fn all_coords(&self) -> impl Iterator<Item = Vec2D> {
        (0..self.content.len()).map(|i| self.coord(i))
    }

    pub fn in_bounds(&self, coord: Vec2D) -> bool {
        self.bounds.contains(coord)
    }

    pub fn width(&self) -> i64 {
        self.bounds.max.x
    }

    pub fn height(&self) -> i64 {
        self.bounds.max.y
    }

    /// Converts coordinate to index space
    fn idx(&self, coord: Vec2D) -> usize {
        let bounds = self.bounds;
        assert!(self.in_bounds(coord), "{coord} is out of bounds {bounds}");

        // Should be safe in general due to constraints of bounds
        (coord.y * self.width() + coord.x).try_into().unwrap()
    }

    /// Converts index to coordinate space
    fn coord(&self, idx: usize) -> Vec2D {
        assert!(idx < self.content.len(), "index out of range");

        let x: i64 = (idx % self.width() as usize).try_into().unwrap();
        let y: i64 = (idx / self.width() as usize).try_into().unwrap();

        Vec2D::new(x, y)
    }
}

impl Grid<char> {
    pub fn from_str(string: &str) -> Self {
        let mut lines = string.lines();

        // If you want a 0x0 grid maybe go somewhere else, huh?
        let first = lines.next().unwrap();
        let width = first.len();
        let mut height = 1;
        let mut content: Vec<char> = Vec::new();
        content.extend(first.chars());

        for line in lines {
            height += 1;

            assert_eq!(
                width,
                line.len(),
                "mismatched line lengths (line 1 [{first}] vs line {height} ({line})"
            );

            content.extend(line.chars());
        }

        Grid::from_parts(width, height, content)
    }
}

impl<T> Index<Vec2D> for Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    type Output = T;

    fn index(&self, coord: Vec2D) -> &Self::Output {
        self.content.index(self.idx(coord))
    }
}

impl<T> Index<(i64, i64)> for Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    type Output = T;

    fn index(&self, coord: (i64, i64)) -> &Self::Output {
        &self[Vec2D::from(coord)]
    }
}

impl<T> IndexMut<Vec2D> for Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    fn index_mut(&mut self, coord: Vec2D) -> &mut Self::Output {
        self.content.index_mut(self.idx(coord))
    }
}

impl<T> IndexMut<(i64, i64)> for Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    fn index_mut(&mut self, coord: (i64, i64)) -> &mut Self::Output {
        &mut self[Vec2D::from(coord)]
    }
}

impl fmt::Display for Grid<char> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid: {}x{} [", self.width(), self.height())?;
        for y in 0..self.height() {
            write!(f, "  ")?;
            for x in 0..self.width() {
                f.write_char(self[Vec2D::new(x, y)])?;
            }
            f.write_char('\n')?;
        }
        f.write_char(']')?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filled_every_element_as_expected() {
        let grid = Grid::new(2, 3, 'x');

        for x in 0..2 {
            for y in 0..3 {
                assert_eq!(grid[Vec2D::new(x, y)], 'x');
            }
        }
    }

    #[test]
    #[should_panic]
    fn filled_overflow_panics() {
        Grid::new(2, usize::MAX, 'x');
    }

    #[test]
    #[should_panic = "(2, 1) is out of bounds ((0, 0)..(2, 3))"]
    fn index_width_out_of_range_panics() {
        let grid = Grid::new(2, 3, 'x');

        let _ = grid[(2, 1)];
    }

    #[test]
    #[should_panic = "(1, 3) is out of bounds ((0, 0)..(2, 3))"]
    fn index_height_out_of_range_panics() {
        let grid = Grid::new(2, 3, 'x');

        let _ = grid[(1, 3)];
    }

    #[test]
    fn writes_possible() {
        let mut grid = Grid::new(2, 3, 'a');

        grid[(1, 1)] = 'b';

        assert_eq!(grid[(1, 1)], 'b');
    }

    #[test]
    fn from_str_simple() {
        let grid = Grid::from_str("ab\ncd");

        assert_eq!(grid[(0, 0)], 'a');
        assert_eq!(grid[(1, 0)], 'b');
        assert_eq!(grid[(0, 1)], 'c');
        assert_eq!(grid[(1, 1)], 'd');
    }

    #[test]
    fn idx_coord_inverse() {
        let grid = Grid::new(100, 100, 'a');

        for x in 0..100 {
            for y in 0..100 {
                let coord: Vec2D = (x, y).into();
                assert_eq!(coord, grid.coord(grid.idx(coord)))
            }
        }
    }

    #[test]
    fn all_coords() {
        let grid = Grid::new(100, 100, 'a');

        let coords: Vec<_> = grid.all_coords().collect();

        assert_eq!(coords.len(), 100 * 100);

        for x in 0..100 {
            for y in 0..100 {
                assert!(coords.contains(&(x, y).into()));
            }
        }
    }
}
