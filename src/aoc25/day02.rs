use std::ops::RangeInclusive;
use regex::Regex;
use crate::PuzzleResult;
// use regress;

pub fn part1(string: &str) -> PuzzleResult {
    // let regex = regress::Regex::new(r"^(\d+)(\1)$").unwrap();
    let r = parse(string).flat_map(|r|
        r.filter(|x| {
            // regex.find(x.to_string().as_str()).is_some()
            let s = x.to_string();
            let group_len = s.len() / 2;
            s[0..group_len] == s[group_len..s.len()]
        })
    ).sum();
    PuzzleResult::I64(r)
}

pub fn part2(string: &str) -> PuzzleResult {
    // let regex =  regress::Regex::new(r"^(\d+)(\1)+$").unwrap();
    let r = parse(string).flat_map(|r| {
        r.filter(|x| {
            // regex.find(x.to_string().as_str()).is_some()
            let s = x.to_string();
            let len = s.len();
            (1..=(len /2))
                .filter(|group_size| len % group_size == 0)
                .any(|group_size| {
                    let group = &s[..group_size];
                    (group_size..len).step_by(group_size).all(|x| group == &s[x..x+group_size])
                })
        })
    }).sum();
    PuzzleResult::I64(r)
}

fn parse(line: &str) -> impl Iterator<Item=RangeInclusive<i64>> + '_ {
    let regex = Regex::new(r"^(\d+)-(\d+)$").unwrap();
    line.split(",")
        .filter(|s| !s.is_empty())
        .filter_map(move |s| regex.captures(s))
        .map(|c|
            c.get(1).unwrap().as_str().parse().unwrap()..=c.get(2).unwrap().as_str().parse().unwrap()
        )
}

const EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

crate::aoc! {
    part1 { EXAMPLE => 1227775554 }
}
