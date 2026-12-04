use crate::PuzzleResult;
use rustc_hash::FxHashMap;
use std::cmp;

pub fn part1(string: &str) -> PuzzleResult {
    let (mut l_list, mut r_list): (Vec<_>, Vec<_>) = parse(string).unzip();
    l_list.sort_unstable();
    r_list.sort_unstable();
    PuzzleResult::I64(l_list
        .into_iter()
        .zip(r_list)
        .map(|(l, r)| cmp::max(l, r) - cmp::min(l, r))
        .sum::<i64>())
}

pub fn part2(string: &str) -> PuzzleResult {
    let mut count_map = FxHashMap::<i64, (bool, i64)>::default();
    parse(string).for_each(|(l, r)| {
        count_map.entry(l).or_default().0 = true;
        count_map.entry(r).or_default().1 += 1;
    });
    PuzzleResult::I64(count_map
        .into_iter()
        .filter(|(_, (seen, _))| *seen)
        .map(|(l, (_, c))| l * c)
        .sum::<i64>())
}

fn parse(lines: &str) -> impl Iterator<Item=(i64, i64)> + '_ {
    lines
        .lines()
        .map(|line| line.split_once("   ").unwrap())
        .map(|(l, r)| (l.parse::<i64>().unwrap(), r.parse::<i64>().unwrap()))
}

const EXAMPLE: &str = "\
3   4
4   3
2   5
1   3
3   9
3   3
";

crate::aoc! {
    part1 { EXAMPLE => 11 }
}
