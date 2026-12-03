use crate::grid::Grid;
use std::cmp::min;
use std::error::Error;
use std::fs;

pub fn part1() -> Result<usize, Box<dyn Error>> {
    let grid = Grid::from_str(fs::read_to_string("inputs/day3.txt")?.as_str());

    Ok(count_squares(&grid))
}

fn count_squares(grid: &Grid<char>) -> usize {
    let mut squares: usize = 0;
    for top_left in grid.all_coords() {
        if !tree(&grid, top_left) {
            continue;
        }

        let max_size = min(grid.width - top_left.0, grid.height - top_left.1);

        for size in 1..max_size {
            if other_corners(top_left, size).iter().all(|c| tree(grid, *c)) {
                squares += 1;
            }
        }
    }
    squares
}

fn other_corners(top_left: (usize, usize), size: usize) -> [(usize, usize); 3] {
    assert!(size > 0);
    let (x1, y1) = top_left;
    let x2 = x1 + size;
    let y2 = y1 + size;
    [(x1, y2), (x2, y1), (x2, y2)]
}

fn tree(grid: &Grid<char>, coord: (usize, usize)) -> bool {
    grid[coord] == '#'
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
