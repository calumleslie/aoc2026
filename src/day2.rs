use crate::util::cardinality;
use std::{error::Error, fs};

const PATTERN: &str = "roygbv";
const LEN: usize = PATTERN.len();

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Robot {
    position: usize,
    travelled: usize,
}

impl Robot {
    fn new() -> Self {
        Self {
            position: 0,
            travelled: 0,
        }
    }

    fn move_to(self: &mut Self, destination: usize) {
        self.travelled += distance(self.position, destination);
        self.position = destination;
    }
}

pub fn part1() -> Result<usize, Box<dyn Error>> {
    let program = fs::read_to_string("inputs/day2.txt")?;
    Ok(travelled(program.as_str()))
}

pub fn part2() -> Result<usize, Box<dyn Error>> {
    let program = fs::read_to_string("inputs/day2.txt")?;
    Ok(max_distance(program.as_str()))
}

fn max_distance(program: &str) -> usize {
    // I'm sure there's a neat version of this where it's just a sort but I'm
    // not in that headspace right now.
    let mut available_instructions = cardinality(to_indexes(program));
    let mut robot = Robot::new();

    'outer: loop {
        for index in best_indexes(robot.position) {
            if *available_instructions.entry(index).or_default() > 0 {
                // Yay!
                robot.move_to(index);
                *available_instructions.get_mut(&index).unwrap() -= 1;
                continue 'outer;
            }
        }
        // No instructions left
        break;
    }

    robot.travelled
}

fn travelled(program: &str) -> usize {
    let mut robot = Robot::new();

    to_indexes(program).for_each(|destination| robot.move_to(destination));

    robot.travelled
}

fn best_indexes(from: usize) -> impl Iterator<Item = usize> {
    (0..LEN).map(move |i| (LEN + from - i) % LEN)
}

fn distance(from: usize, to: usize) -> usize {
    debug_assert!(from < LEN);
    debug_assert!(to < LEN);

    let distance = (LEN + to - from) % LEN;

    // We go the full cycle around if we're moving to the same point in cycle
    if distance == 0 { LEN } else { distance }
}

fn to_indexes(program: &str) -> impl Iterator<Item = usize> {
    program.chars().filter_map(|c| PATTERN.find(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(travelled("obbvb"), 16);
        assert_eq!(travelled("roygbv"), 11);
        assert_eq!(travelled("vbgyor"), 30);
        assert_eq!(travelled("vvvvvv"), 35);
    }

    #[test]
    fn to_indexes_single_example() {
        let indexes: Vec<usize> = to_indexes("roygbv").collect();
        assert_eq!(indexes, &[0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn distance_examples() {
        assert_eq!(distance(0, 1), 1);
        assert_eq!(distance(1, 4), 3);
        assert_eq!(distance(4, 4), 6);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(max_distance("rybryb"), 32);
        assert_eq!(max_distance("vrvbvg"), 33);
        assert_eq!(max_distance("groovyyoyo"), 55);
        assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
        panic!();
    }
}
