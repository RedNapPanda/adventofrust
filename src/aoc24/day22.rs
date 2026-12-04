use crate::PuzzleResult;
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::collections::hash_map::Entry;

const ITERATIONS: usize = 2000;
const MODULO: i64 = 0xffffff;

pub fn part1(string: &str) -> PuzzleResult {
    let result = string.lines()
        .map(|line| {
            (0..ITERATIONS)
                .fold(line.parse::<i64>().unwrap(), |secret, _| next_secret(secret))
        })
        .sum::<i64>();
    PuzzleResult::I64(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    string.par_lines()
        .map(|line| {
            let mut secret = line.parse::<i64>().unwrap();
            let mut prices = vec![(secret % 10, 0); ITERATIONS + 1];
            let mut seen = FxHashMap::default();
            for i in 0..ITERATIONS {
                secret = next_secret(secret);
                let price = secret % 10;
                prices[i + 1] = (price, price - prices[i].0);
                if (3..ITERATIONS).contains(&i) {
                    let seq = (prices[i - 3].1, prices[i - 2].1, prices[i - 1].1, prices[i].1);
                    if seen.contains_key(&seq) {
                        continue;
                    }
                    seen.insert(seq, prices[i].0);
                }
            }
            seen
        })
        .reduce(FxHashMap::default,
                |mut acc, b| {
                    for (seq, price) in b {
                        match acc.entry(seq) {
                            Entry::Occupied(mut entry) => {
                                *entry.get_mut() += price;
                            }
                            Entry::Vacant(entry) => {
                                entry.insert(price);
                            }
                        }
                    }
                    acc
                })
        .values()
        .max()
        .map_or(PuzzleResult::None, |x| PuzzleResult::I64(*x))
}

fn next_secret(mut secret: i64) -> i64 {
    secret ^= secret << 6;
    secret &= MODULO;
    secret ^= secret >> 5;
    secret &= MODULO;
    secret ^= secret << 11;
    secret &= MODULO;
    secret
}

const EXAMPLE: &str = "\
1
10
100
2024
";

crate::aoc! {
    part1 { EXAMPLE => 37327623 }
}
