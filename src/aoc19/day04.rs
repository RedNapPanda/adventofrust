use std::cmp::Ordering;
use rayon::prelude::*;
use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let (start, end) = string.split_once('-')
        .map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))
        .unwrap();
    let count = (start..=end)
        .into_par_iter()
        .filter(|i| solve(i, false))
        .count();
    PuzzleResult::USize(count)
}

pub fn part2(string: &str) -> PuzzleResult {
    let (start, end) = string.split_once('-')
        .map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))
        .unwrap();
    let count = (start..=end)
        .into_par_iter()
        .filter(|i| solve(i, true))
        .count();
    PuzzleResult::USize(count)
}

fn solve(i: &usize, part2: bool) -> bool {
    let mut has_double = false;
    let is = i.to_string();
    let s = is.as_bytes();
    let mut i = 0;
    while i < s.len() - 1 {
        let a = s[i];
        let mut width = 1;
        while i + width < s.len() {
            let b = s[i + width];
            if b < a {
                return false
            }
            match b.cmp(&a) {
                Ordering::Less => { return false }
                Ordering::Greater => { break }
                Ordering::Equal => {
                    let j = i + width + 1;
                    if width == 1 && (j >= s.len() || s[j] != a)  {
                        has_double = true;
                    }
                }
            }
            if !part2 {
                break
            }
            width += 1;
        }
        i += width;
    }
    has_double
}

// No example test: the examples are single passwords, the input is a range.
crate::aoc! {}
