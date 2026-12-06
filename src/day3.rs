use crate::grid::Grid;
use crate::vec2d::Vec2D;
use std::error::Error;
use std::{fs, iter};

/// A square defined by its corners. Technically we do not need to know all the
/// corners (we check the first) but this representation seems neater to me.
#[derive(Debug)]
struct Square {
    corners: [Vec2D; 4],
}

pub fn part1() -> Result<usize, Box<dyn Error>> {
    let grid = Grid::from_str(fs::read_to_string("inputs/day3.txt")?.as_str());

    Ok(count_squares(&grid, aligned_squares))
}

pub fn part2() -> Result<usize, Box<dyn Error>> {
    let grid = Grid::from_str(fs::read_to_string("inputs/day3.txt")?.as_str());

    Ok(count_squares(&grid, squares_in_90deg))
}

fn count_squares<I>(grid: &Grid<char>, squares_of_size: fn(i64) -> I) -> usize
where
    I: Iterator<Item = Square>,
{
    let mut squares: usize = 0;
    for top_left in grid.all_coords() {
        if !tree(grid, top_left) {
            continue;
        }

        for size in 1.. {
            let mut within_bounds = 0;
            squares_of_size(size).for_each(|square| {
                let square = square.translate(top_left);
                if square.in_bounds(grid) {
                    within_bounds += 1;
                }
                if square.in_grid(grid) {
                    squares += 1;
                }
            });
            if within_bounds == 0 {
                // If none of the squares are in bounds, we've hit the maximum size
                break;
            }
        }
    }
    squares
}

/// The general idea here is that each corner can be the "top left"
/// vertex of a rotated square through some 90 degree translation,
/// so by checking each corner against this we find all possible
/// squares
fn squares_in_90deg(size: i64) -> impl Iterator<Item = Square> {
    arc_90deg(size).map(Square::from_top)
}

fn aligned_squares(size: i64) -> impl Iterator<Item = Square> {
    iter::once(aligned_square(size))
}

fn aligned_square(size: i64) -> Square {
    assert!(size > 0);
    Square::from_top((size, 0).into())
}

/// Stupid name but this generates all of the lines starting at 0,0
/// which have the provided length (as manhattan distance) and lie in
/// the 90 degree arc from right of the origin to below the origin
fn arc_90deg(length: i64) -> impl Iterator<Item = Vec2D> {
    (1..=length).map(move |x| {
        let y = length - x;

        Vec2D::new(x, y)
    })
}

fn tree(grid: &Grid<char>, coord: Vec2D) -> bool {
    grid[coord] == '#'
}

impl Square {
    /// Makes a square from its "top right" point, that is a square where
    /// the provided vector is one corner starting from Vec2D::zero(), and
    /// where the square covers the area from that edge to the 90 degree
    /// clockwise rotation of it
    fn from_top(top_right: Vec2D) -> Self {
        let bottom_left = top_right.rotate90();
        let bottom_right = top_right + bottom_left;

        Square {
            corners: [Vec2D::zero(), top_right, bottom_left, bottom_right],
        }
    }

    fn in_bounds(&self, grid: &Grid<char>) -> bool {
        self.corners.iter().all(|corner| grid.in_bounds(*corner))
    }

    fn in_grid(&self, grid: &Grid<char>) -> bool {
        self.in_bounds(grid) && self.corners.iter().all(|corner| tree(grid, *corner))
    }

    fn translate(&self, distance: Vec2D) -> Square {
        return Square {
            corners: self.corners.map(|corner| corner + distance),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Example(&'static str, usize);

    const PART1_EXAMPLES: &[Example] = &[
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

    const PART2_EXAMPLES: &[Example] = &[
        Example(
            "#...#
.....
.....
.....
#...#",
            1,
        ),
        Example(
            "..#..
.....
#...#
.....
..#..",
            1,
        ),
        Example(
            "....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        Example(
            "#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        Example(
            "#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ];

    #[test]
    fn count_squares_aligned_examples() {
        for Example(s, expected_squares) in PART1_EXAMPLES {
            let grid = Grid::from_str(s);

            assert_eq!(
                *expected_squares,
                count_squares(&grid, aligned_squares),
                "Answer for {grid}"
            );
        }
    }

    #[test]
    fn count_squares_unaligned_examples() {
        for Example(s, expected_squares) in PART2_EXAMPLES {
            let grid = Grid::from_str(s);

            assert_eq!(
                *expected_squares,
                count_squares(&grid, squares_in_90deg),
                "Answer for {grid}"
            );
        }
    }
}
