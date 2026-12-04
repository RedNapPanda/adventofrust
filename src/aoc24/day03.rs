use crate::PuzzleResult;
use regex::{Captures, Regex};

pub fn part1(string: &str) -> PuzzleResult {
    let regex = &Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
    PuzzleResult::I64(parse(string, regex)
        .map(|c| c[1].parse::<i64>().unwrap() * c[2].parse::<i64>().unwrap())
        .sum::<i64>())
}

pub fn part2(string: &str) -> PuzzleResult {
    let regex = &Regex::new(r"mul\((\d+),(\d+)\)|do\(\)|don't\(\)").unwrap();
    PuzzleResult::I64(parse(string, regex)
        .fold((0, true), |(v, toggle), c| match c.get(1) {
            Some(_) => {
                let r = c[1].parse::<i64>().unwrap() * c[2].parse::<i64>().unwrap();
                (v + r * toggle as i64, toggle)
            }
            _ => (v, c[0].len() == 4),
        })
        .0)
}

fn parse<'a>(lines: &'a str, regex: &'a Regex) -> impl Iterator<Item=Captures<'a>> + 'a {
    lines.lines().flat_map(move |l| regex.captures_iter(l))
}

const EXAMPLE: &str = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";

crate::aoc! {
    part1 { EXAMPLE => 161 }
}
