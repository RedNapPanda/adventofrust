use crate::PuzzleResult;
use itertools::Itertools;

pub fn part1(string: &str) -> PuzzleResult {
    PuzzleResult::USize(build_levels(string)
        .filter(|levels| is_valid_skip(levels.clone(), None))
        .count())
}

pub fn part2(string: &str) -> PuzzleResult {
    let levels = build_levels(string).collect_vec();
    PuzzleResult::USize(levels.iter()
        .filter(|&level| {
            (0..levels.len()).any(|i| is_valid_skip(level.clone(), Some(i)))
        })
        .count())
}
fn build_levels(
    lines: &str,
) -> impl Iterator<Item=impl Iterator<Item=i64> + Clone + '_> + '_ {
    lines
        .lines()
        .map(|line| line.split_whitespace().map(|s| s.parse::<i64>().unwrap()))
}

fn is_valid_skip<I>(levels: I, skip: Option<usize>) -> bool
where
    I: Iterator<Item=i64> + Clone,
{
    let mut iter = levels
        .clone()
        .enumerate()
        .filter_map(|(i, v)| {
            if skip.is_some_and(|x| x == i) {
                return None;
            }
            Some(v)
        })
        .peekable();
    let a = iter.next().unwrap();
    let b = *iter.peek().unwrap();
    let (_, valid) = iter.fold((a, true), |(l, res), r| {
        (r, res && l != r && (l < r) == (a < b) && (l - r).abs() < 4)
    });
    valid
}

const EXAMPLE: &str = "\
7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9
";

crate::aoc! {
    part1 { EXAMPLE => 2 }
}
