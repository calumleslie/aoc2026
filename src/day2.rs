use std::{error::Error, fs};

const PATTERN: &str = "roygbv";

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

fn travelled(program: &str) -> usize {
    let mut robot = Robot::new();

    to_indexes(program).for_each(|destination| robot.move_to(destination));

    robot.travelled
}

fn distance(from: usize, to: usize) -> usize {
    let length = PATTERN.len();

    debug_assert!(from < length);
    debug_assert!(to < length);

    let distance = (PATTERN.len() + to - from) % PATTERN.len();

    // We go the full cycle around if we're moving to the same point in cycle
    if distance == 0 { length } else { distance }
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
}
