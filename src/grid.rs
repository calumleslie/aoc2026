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
    pub width: usize,
    pub height: usize,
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

        Grid {
            width,
            height,
            content,
        }
    }

    #[cfg(test)]
    pub fn new(width: usize, height: usize, value: T) -> Self {
        let elements = width.strict_mul(height);

        Grid::from_parts(width, height, Vec::from_fn(elements, |_| value))
    }

    pub fn all_coords(&self) -> impl Iterator<Item = (usize, usize)> {
        (0..self.content.len()).map(|i| self.idx_to_coord(i))
    }

    pub fn in_bounds(&self, coord: (usize, usize)) -> bool {
        return coord.0 < self.width && coord.1 < self.height;
    }

    /// Converts coordinate to index space (without checking it)
    fn idx(&self, x: usize, y: usize) -> usize {
        let width = self.width;
        let height = self.height;
        assert!(
            self.in_bounds((x, y)),
            "({x},{y}) is out of bounds of {width}x{height} grid"
        );

        y * width + x
    }

    fn coord_to_idx(&self, coord: (usize, usize)) -> usize {
        self.idx(coord.0, coord.1)
    }

    fn idx_to_coord(&self, idx: usize) -> (usize, usize) {
        assert!(idx < self.content.len(), "index out of range");

        (idx % self.width, idx / self.width)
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

impl<T> Index<(usize, usize)> for Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    type Output = T;

    fn index(&self, coord: (usize, usize)) -> &Self::Output {
        self.content.index(self.coord_to_idx(coord))
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T>
where
    T: Copy + Clone + Eq + Debug,
{
    fn index_mut(&mut self, coord: (usize, usize)) -> &mut Self::Output {
        self.content.index_mut(self.coord_to_idx(coord))
    }
}

impl fmt::Display for Grid<char> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid: {}x{} [", self.width, self.height)?;
        for y in 0..self.height {
            write!(f, "  ")?;
            for x in 0..self.width {
                f.write_char(self[(x, y)])?;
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
                assert_eq!(grid[(x, y)], 'x');
            }
        }
    }

    #[test]
    #[should_panic]
    fn filled_overflow_panics() {
        Grid::new(2, usize::MAX, 'x');
    }

    #[test]
    #[should_panic = "(2,1) is out of bounds of 2x3 grid"]
    fn index_width_out_of_range_panics() {
        let grid = Grid::new(2, 3, 'x');

        let _ = grid[(2, 1)];
    }

    #[test]
    #[should_panic = "(1,3) is out of bounds of 2x3 grid"]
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
                let coord = (x, y);
                assert_eq!(coord, grid.idx_to_coord(grid.coord_to_idx(coord)))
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
                assert!(coords.contains(&(x, y)));
            }
        }
    }
}
