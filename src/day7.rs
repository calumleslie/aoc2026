use crate::day7::Location::{Between, Offset, Resolved};
use crate::vec2d::Vec2D;
use regex::regex;
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq)]
enum Location {
    Resolved(Vec2D),
    Offset(Vec2D, String),
    Between(String, String),
}

pub fn part1() -> Result<Vec2D, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day7.txt")?;
    let instructions = parse(input.lines());

    Ok(locate("SHOVEL", &instructions))
}

/// Assumption: We don't need to do any simultaneous lookups, we can just
/// recurse. Seems to work for the example they have. They wouldn't be mean,
/// right?
fn locate(entity: &str, instructions: &HashMap<String, Location>) -> Vec2D {
    let instruction = instructions.get(entity);
    if instruction.is_none() {
        panic!("Could not find {entity}");
    }

    let instruction = instruction.unwrap();

    match instruction {
        Resolved(r) => *r,
        Offset(offset, other) => {
            let other_loc = locate(other, instructions);
            *offset + other_loc
        }
        Between(other1, other2) => {
            let other1_loc = locate(other1, instructions);
            let other2_loc = locate(other2, instructions);
            let diff = other2_loc - other1_loc;
            let halfway_diff: Vec2D = (diff.x / 2, diff.y / 2).into();
            other1_loc + halfway_diff
        }
    }
}

fn parse<'a>(lines: impl Iterator<Item = &'a str>) -> HashMap<String, Location> {
    lines.map(parse_line).collect()
}

fn parse_line(line: &str) -> (String, Location) {
    let captures = regex!(
        r"(?x)
        (?P<name>[A-Z]+)\ is
        (?:
          (?:\ at\ (?P<xr>[0-9]+),(?P<yr>[0-9]+))
          |(?:\ (?P<xo>[0-9+-]+),(?P<yo>[0-9+-]+)\ from\ (?P<other>[A-Z]+))
          |(?:\ between\ (?P<b1>[A-Z]+)\ and\ (?P<b2>[A-Z]+))
        )
        "
    )
    .captures(line);

    if !captures.is_some() {
        panic!("could not parse line: {line}");
    }

    let captures = captures.unwrap();

    let name = captures.name("name").unwrap().as_str().to_string();

    let location = if let (Some(x), Some(y)) = (captures.name("xr"), captures.name("yr")) {
        Location::Resolved(vec_from(x.as_str(), y.as_str()))
    } else if let (Some(x), Some(y), Some(other)) = (
        captures.name("xo"),
        captures.name("yo"),
        captures.name("other"),
    ) {
        Location::Offset(vec_from(x.as_str(), y.as_str()), other.as_str().to_string())
    } else if let (Some(b1), Some(b2)) = (captures.name("b1"), captures.name("b2")) {
        Location::Between(b1.as_str().to_string(), b2.as_str().to_string())
    } else {
        panic!("could not match parse output to known pattern: {line} / {captures:?}");
    };

    (name, location)
}

fn vec_from(x_str: &str, y_str: &str) -> Vec2D {
    let x_val = i64::from_str(x_str).unwrap();
    let y_val = i64::from_str(y_str).unwrap();

    (x_val, y_val).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn parse_example() {
        let parsed = parse(EXAMPLE.lines());

        let mut keys: Vec<_> = parsed.keys().collect();
        keys.sort();
        assert_eq!(keys, vec!["A", "B", "C", "D", "E", "F", "G", "SHOVEL"]);
    }

    #[test]
    fn locate_example() {
        let instructions = parse(EXAMPLE.lines());

        assert_eq!(
            Vec2D::new(10185, 13797),
            locate(&"SHOVEL".to_string(), &instructions)
        );
    }
}
