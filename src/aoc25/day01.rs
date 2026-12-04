use crate::PuzzleResult;
use num::Integer;
use regex::Regex;

pub fn part1(string: &str) -> PuzzleResult {
    let (_, c) = parse(string).fold(
        (50, 0),
        |(x, c), direction| {
            let r = match direction {
                Direction::Left(val) => x - val,
                Direction::Right(val) => x + val,
            }.mod_floor(&100);
            (r, c + (r == 0) as i32)
        }
    );
    PuzzleResult::I32(c)
}

pub fn part2(string: &str) -> PuzzleResult {
    let iter = parse(string);
    let (_, c) = iter.fold(
        (50, 0),
        |(x, c), d| {
            let r = rotate(x, &d);
            let rv = r.0.mod_floor(&100);
            (rv, c + r.1 + (rv == 0) as i32)
        }
    );
    PuzzleResult::I32(c)
}

fn rotate(start: i32, direction: &Direction) -> (i32, i32) {
    let mut c = 0;
    let mut v = start;
    let r = match *direction {
        Direction::Left(mut val) => {
            if val >= 100 {
                c += val / 100;
                val %= 100;
            }
            if v >= val {
                v -= val;
            } else {
                v += 100 - val;
                c += (start != 0 && v != 0 && v != 100) as i32;
            }
            v
        },
        Direction::Right(mut val) => {
            if val >= 100 {
                c += val / 100;
                val %= 100;
            }
            if 99 - v >= val {
                v += val;
            } else {
                v -= 100 - val;
                c += (start != 0 && v != 0 && v != 100) as i32;
            }
            v
        },
    };
    (r, c)
}

fn parse(lines: &str) -> impl Iterator<Item=Direction> + '_ + Clone {
    let regex = Regex::new(r"^([LR])(\d+)$").unwrap();
    lines
        .lines()
        .map(move |line| regex.captures(line).unwrap())
        .map(|captures| {
            let value: i32 = captures.get(2).unwrap().as_str().parse().unwrap();
            match captures.get(1).unwrap().as_str() {
                "L" => Direction::Left(value),
                _ => Direction::Right(value),
            }
        })
}

#[derive(Debug)]
enum Direction {
    Left(i32),
    Right(i32),
}

const EXAMPLE: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";

crate::aoc! {
    part1 { EXAMPLE => 3 }
}
