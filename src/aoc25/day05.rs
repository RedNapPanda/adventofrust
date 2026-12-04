use std::ops::RangeInclusive;
use itertools::Itertools;
use regex::Regex;
use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let (ranges, ids) = parse(string);
    let count = ids.iter()
        .filter(|id| {
            ranges.iter()
                .any(|r| r.contains(id))
        })
        .count();
    PuzzleResult::USize(count)
}

pub fn part2(string: &str) -> PuzzleResult {
    let mut count = 0;
    let (ranges, _) = parse(string);
    let last = ranges.into_iter()
        .sorted_by(|x, y| y.end().cmp(x.end()))
        .reduce(|prev, curr| {
            if prev.start() > curr.end() {
                count += prev.clone().count();
                curr
            } else {
                let start = *curr.start().min(prev.start());
                let end = *prev.end();
                start..=end
            }
        });
    count += last.unwrap().count();
    PuzzleResult::USize(count)
}

fn parse(string: &str) -> (Vec<RangeInclusive<i64>>, Vec<i64>) {
    let regex = Regex::new(r"(\d+)-(\d+)").unwrap();
    let break_line = string.lines().find_position(|line| line.is_empty()).unwrap().0;
    let ranges = string.lines()
        .take(break_line)
        .map(|s| {
            let c = regex.captures(s).unwrap();
            let start = c.get(1).unwrap().as_str().parse().unwrap();
            let end = c.get(2).unwrap().as_str().parse().unwrap();
            start..=end
        })
        .collect::<Vec<_>>();
    let ids = string.lines()
        .skip(break_line + 1)
        .flat_map(|s| s.parse())
        .collect::<Vec<_>>();
    (ranges, ids)
}

const EXAMPLE: &str = "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32
";

crate::aoc! {
    part1 { EXAMPLE => 3 }
}
