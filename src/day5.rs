use regex::Match;
use regex::regex;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::error::Error;
use std::fs;
use std::str::FromStr;

pub fn part1() -> Result<usize, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day5.txt")?;
    let ops = Op::parse(input.as_str());

    Ok(all_results(ops, 3, Op::apply).iter().sum())
}

pub fn part2() -> Result<usize, Box<dyn Error>> {
    let input = fs::read_to_string("inputs/day5.txt")?;
    let ops = Op::parse(input.as_str());

    Ok(all_results(ops, usize::MAX, apply_op_4digit).iter().sum())
}

/// Hell mend you if you put a number higher than 9 in any of these
/// That's on you
/// That's your fault
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    /// [A]
    Num(usize),
    /// [*A]
    Mult(usize),
    /// [/A] (rounds down)
    Div(usize),
    /// [A->B]
    Rep(usize, usize),
    /// oct
    Oct,
    /// bksp
    Bksp,
}

impl Op {
    fn parse(input: &str) -> Vec<Op> {
        regex!(
            r"(?x)
            \[(?:\*(?P<mul>[0-9]))
            | (?:/(?P<div>[0-9]))
            | (?:(?P<rep1>[0-9])->(?P<rep2>[0-9]))
            | (?P<num>[0-9]) # Must appear later due to over-eager regex
            | (?P<oct>oct)
            | (?P<bksp>bksp)
            \]"
        )
        .captures_iter(input)
        .map(|capture| {
            if let Some(num) = capture.name("num") {
                Op::Num(match_to_num(num))
            } else if let Some(num) = capture.name("mul") {
                Op::Mult(match_to_num(num))
            } else if let Some(num) = capture.name("div") {
                Op::Div(match_to_num(num))
            } else if let (Some(rep1), Some(rep2)) = (capture.name("rep1"), capture.name("rep2")) {
                Op::Rep(match_to_num(rep1), match_to_num(rep2))
            } else if let Some(_) = capture.name("oct") {
                Op::Oct
            } else if let Some(_) = capture.name("bksp") {
                Op::Bksp
            } else {
                // I claim
                unreachable!()
            }
        })
        .collect()
    }

    fn apply(&self, current: usize) -> usize {
        match *self {
            Op::Num(num) => current * 10 + num,
            Op::Mult(num) => current * num,
            Op::Div(num) => current / num,
            Op::Rep(from, to) => Self::apply_rep(from, to, current),
            Op::Oct => {
                let octal = format!("{current:o}");
                usize::from_str_radix(octal.as_str(), 10).unwrap()
            }
            Op::Bksp => current / 10,
        }
    }

    fn apply_rep(from: usize, to: usize, current: usize) -> usize {
        // Special case 0 since our loop will treat it as having "zero" digits
        // and fixing that doesn't seem worthwhile right now
        if current == 0 {
            return if from == 0 { to } else { current };
        }

        let mut remaining = current;
        let mut result = 0;
        let mut col = 1;
        while remaining > 0 {
            let val = remaining % 10;
            let to_use = if val == from { to } else { val };
            result += to_use * col;
            remaining = remaining / 10;

            col *= 10;
        }
        result
    }
}

fn all_results<A>(ops: Vec<Op>, max_len: usize, apply_op: A) -> HashSet<usize>
where
    A: Fn(&Op, usize) -> usize,
{
    let mut seen: HashSet<usize> = HashSet::new();
    // (value, depth); breadth-first search so should always encounter
    // earliest depth first
    let mut to_check: VecDeque<(usize, usize)> = VecDeque::new();
    to_check.push_back((0, 0));
    seen.insert(0);

    while let Some((curr, depth)) = to_check.pop_front() {
        if depth == max_len {
            // Don't descend further
            continue;
        }

        for op in &ops {
            let next = apply_op(op, curr); //op.apply(curr);
            if seen.insert(next) {
                to_check.push_back((next, depth + 1));
            }
        }
    }

    seen
}

fn match_to_num(m: Match) -> usize {
    usize::from_str(m.as_str()).unwrap()
}

fn apply_op_4digit(op: &Op, val: usize) -> usize {
    let result = op.apply(val);

    if result > 9999 { val } else { result }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_all_programs_from_examples() {
        let ops = Op::parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        println!("{ops:?}");
        assert_eq!(all_results(ops, 3, Op::apply).iter().sum::<usize>(), 4268);
    }

    #[test]
    fn sum_all_possible_4digit_programs_from_examples() {
        let ops = Op::parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        println!("{ops:?}");

        assert_eq!(
            all_results(ops, usize::MAX, apply_op_4digit)
                .iter()
                .sum::<usize>(),
            35332647
        );
    }

    #[test]
    fn run_program_examples() {
        assert_program_result("", 0);
        assert_program_result("[9][oct][bksp]", 1);
        assert_program_result("[9][/2][/2]", 2);
        assert_program_result("[9][/2]", 4);
        assert_program_result("[9][oct][/2]", 5);
        assert_program_result("[9][*9][bksp]", 8);
        assert_program_result("[9]", 9);
        assert_program_result("[9][oct]", 11);
        assert_program_result("[9][oct][oct]", 13);
        assert_program_result("[9][/2][*9]", 36);
        assert_program_result("[9][*9][/2]", 40);
        assert_program_result("[9][9][/2]", 49);
        assert_program_result("[9][*9]", 81);
        assert_program_result("[9][*9][1->9]", 89);
        assert_program_result("[9][9]", 99);
        assert_program_result("[9][oct][9]", 119);
        assert_program_result("[9][*9][oct]", 121);
        assert_program_result("[9][9][oct]", 143);
        assert_program_result("[9][*9][*9]", 729);
        assert_program_result("[9][*9][9]", 819);
        assert_program_result("[9][9][*9]", 891);
        assert_program_result("[9][9][9]", 999);
    }

    fn assert_program_result(program_str: &str, expected: usize) {
        let mut result = 0usize;
        let instructions = Op::parse(program_str);
        instructions.iter().for_each(|op| result = op.apply(result));
        println!("{result}: {instructions:?}");
        assert_eq!(result, expected, "Unexpected result from {program_str}");
    }

    #[test]
    fn parse_examples() {
        assert_eq!(
            Op::parse("[1] [*2] [/3] [4->5] [oct] [bksp]"),
            vec![
                Op::Num(1),
                Op::Mult(2),
                Op::Div(3),
                Op::Rep(4, 5),
                Op::Oct,
                Op::Bksp
            ]
        )
    }

    #[test]
    fn apply_examples() {
        assert_eq!(Op::Num(3).apply(0), 3);
        assert_eq!(Op::Num(3).apply(3), 33);

        assert_eq!(Op::Mult(11).apply(123), 1353);

        assert_eq!(Op::Div(7).apply(118), 16);
        assert_eq!(Op::Div(7).apply(16), 2);

        assert_eq!(Op::Rep(1, 8).apply(101), 808);
        assert_eq!(Op::Rep(0, 8).apply(101), 181);
        assert_eq!(Op::Rep(0, 8).apply(0), 8);

        assert_eq!(Op::Oct.apply(123), 173);
        assert_eq!(Op::Oct.apply(173), 255);

        assert_eq!(Op::Bksp.apply(26), 2);
        assert_eq!(Op::Bksp.apply(2), 0);
        assert_eq!(Op::Bksp.apply(0), 0);
    }
}
