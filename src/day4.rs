use std::{error::Error, fs};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Requirement {
    pos: usize,
    char: char,
}

pub fn part1() -> Result<usize, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day4.txt")?;

    let result = input
        .lines()
        .map(|line| {
            #[cfg(debug_assertions)]
            println!("{line}");
            let requirements = Requirement::parse(line);
            min_seq_length(requirements)
        })
        .sum();

    Ok(result)
}

pub fn part2() -> Result<usize, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day4.txt")?;
    let input = input.replace("\n", "");

    let requirements = Requirement::parse(input.as_str());
    Ok(min_seq_length(requirements))
}

fn min_seq_length(requirements: Vec<Requirement>) -> usize {
    if requirements.is_empty() {
        return 1;
    }

    let max_pos = requirements.iter().map(|r| r.pos).max().unwrap();

    for len in 1..=(max_pos + 1) {
        if can_use_seq_length(&requirements, len) {
            return len;
        }
    }
    unreachable!(); // I hope
}

#[cfg(debug_assertions)]
fn print_allocations(allocations: Vec<Option<char>>) {
    let repr: String = allocations.iter().map(|o| o.unwrap_or('?')).collect();
    println!("{repr}");
}

fn can_use_seq_length(requirements: &Vec<Requirement>, size: usize) -> bool {
    let mut allocations: Vec<Option<char>> = Vec::from_fn(size, |_| Default::default());

    for requirement in requirements {
        let pos = requirement.pos % size;
        let allocation = allocations[pos];
        if allocation.is_none_or(|a| a == requirement.char) {
            allocations[pos] = Some(requirement.char);
        } else {
            #[cfg(debug_assertions)]
            {
                println!("Can't allocate {requirement:?} as allocated to {allocation:?} already");
                print_allocations(allocations);
            }
            return false;
        }
    }
    true
}

impl Requirement {
    fn new(pos: usize, char: char) -> Self {
        Requirement { pos, char }
    }

    fn parse(s: &str) -> Vec<Self> {
        s.char_indices()
            .filter(|(_, c)| *c != '?')
            .map(|(i, c)| Self::new(i, c))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::day4::{Requirement, min_seq_length};

    struct Example(&'static str, usize);

    const PART1_EXAMPLES: &[Example] = &[
        Example("o??v???y", 5),
        Example("??bg?v??", 4),
        Example("??b?????", 1),
    ];

    #[test]
    fn parse_example() {
        assert_eq!(
            Requirement::parse("o??v???y"),
            vec![
                Requirement::new(0, 'o'),
                Requirement::new(3, 'v'),
                Requirement::new(7, 'y'),
            ]
        );
    }

    #[test]
    fn find_minimum_seq_examples() {
        for example in PART1_EXAMPLES {
            let requirements = Requirement::parse(example.0);
            assert_eq!(min_seq_length(requirements), example.1);
        }
    }
}
