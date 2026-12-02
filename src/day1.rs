use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::fs::read_to_string;
use std::hash::Hash;
use std::path::Path;
use std::{num::ParseIntError, str::FromStr};

pub fn part1() -> Result<u64, Box<dyn Error>> {
    let input = read("inputs/day1.txt")?;

    Ok(top3_product(input))
}

fn read<P>(filename: P) -> Result<Vec<u64>, Box<dyn Error>>
where
    P: AsRef<Path>,
{
    let input = read_to_string(filename)?;

    Ok(parse(input.as_str())?)
}

fn top3_product(values: Vec<u64>) -> u64 {
    ordered_by_count(values)[..3]
        .iter()
        .map(|(value, _)| value)
        .product()
}

fn parse(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input.lines().map(u64::from_str).collect()
}

fn cardinality<T: Hash + Copy + Eq>(values: Vec<T>) -> HashMap<T, u64> {
    let mut result = HashMap::new();
    for value in values {
        result.entry(value).and_modify(|c| *c += 1).or_insert(1);
    }
    result
}

fn ordered_by_count<T: Hash + Copy + Eq>(values: Vec<T>) -> Vec<(T, u64)> {
    let cardinality = cardinality(values);
    let mut counts: Vec<_> = cardinality.into_iter().collect();
    counts.sort_by_key(|(_, count)| Reverse(*count));
    counts
}

#[cfg(test)]
mod tests {
    use crate::day1::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    pub fn parse_example() {
        assert_eq!(example().len(), 21);
    }

    #[test]
    pub fn cardinality_example() {
        let counts = cardinality(example());
        assert_eq!(counts[&76], 4);
    }

    #[test]
    pub fn top3_product_example() {
        assert_eq!(top3_product(example()), 186276);
    }

    fn example() -> Vec<u64> {
        parse(EXAMPLE).unwrap()
    }
}
