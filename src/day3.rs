use crate::grid::Grid;
use crate::vec2d::Vec2D;
use std::cmp::min;
use std::error::Error;
use std::fs;

/// A square defined by its corners. Technically we do not need to know all the
/// corners (we check the first) but this representation seems neater to me.
struct Square {
    corners: [Vec2D; 4],
}

pub fn part1() -> Result<usize, Box<dyn Error>> {
    let grid = Grid::from_str(fs::read_to_string("inputs/day3.txt")?.as_str());

    Ok(count_squares(&grid))
}

fn count_squares(grid: &Grid<char>) -> usize {
    let mut squares: usize = 0;
    for top_left in grid.all_coords() {
        if !tree(grid, top_left) {
            continue;
        }

        squares += aligned_squares(grid, top_left)
            .filter(|square| square.in_grid(grid))
            .count();
    }
    squares
}

fn aligned_squares(grid: &Grid<char>, origin: Vec2D) -> impl Iterator<Item = Square> {
    let max_size = min(grid.width() - origin.x, grid.height() - origin.y);

    (1..max_size).map(move |size| aligned_square(origin, size))
}

fn aligned_square(origin: Vec2D, size: i64) -> Square {
    assert!(size > 0);
    Square {
        corners: [
            origin,
            origin + Vec2D::new(0, size),
            origin + Vec2D::new(size, 0),
            origin + Vec2D::new(size, size),
        ],
    }
}

fn tree(grid: &Grid<char>, coord: Vec2D) -> bool {
    grid[coord] == '#'
}

impl Square {
    fn in_grid(&self, grid: &Grid<char>) -> bool {
        self.corners
            .iter()
            .all(|corner| grid.in_bounds(*corner) && tree(grid, *corner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Example(&'static str, usize);

    const EXAMPLES: &[Example] = &[
        Example(
            "#...#
.....
.....
.....
#...#",
            1,
        ),
        Example(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        Example(
            "#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        Example(
            "#####
#####
#####
#####
#####",
            30,
        ),
    ];

    #[test]
    fn count_squares_examples() {
        for Example(s, expected_squares) in EXAMPLES {
            let grid = Grid::from_str(s);

            assert_eq!(*expected_squares, count_squares(&grid));
        }
    }
}
