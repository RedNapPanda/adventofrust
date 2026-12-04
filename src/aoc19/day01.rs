use crate::PuzzleResult;
use itertools::Itertools;

pub fn part1(string: &str) -> PuzzleResult {
    let result = string.lines()
        .map(|l| l.parse::<i32>().unwrap() / 3 - 2)
        .sum::<i32>();
    PuzzleResult::I32(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let mut result = string.lines()
        .map(|l| l.parse::<i32>().unwrap())
        .collect_vec();
    let mut fuel = 0usize;
    while !result.is_empty() {
        result.retain_mut(|x| {
            *x = *x / 3 - 2;
            if *x > 0 {
                fuel += *x as usize;
                true
            } else {
                false
            }
        });
    }
    PuzzleResult::USize(fuel)
}

const EXAMPLE: &str = "\
12
14
1969
100756
";

crate::aoc! {
    part1 { EXAMPLE => 34241 }
}
