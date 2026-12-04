use crate::aoc19::intcode::intcode::Intcode;
use crate::PuzzleResult;
use itertools::Itertools;
use rayon::prelude::*;

pub fn part1(string: &str) -> PuzzleResult {
    let mut intcode = Intcode::from(string);
    intcode.code[1] = 12;
    intcode.code[2] = 2;
    while intcode.execute() {}
    PuzzleResult::USize(intcode.code[0])
}

pub fn part2(string: &str) -> PuzzleResult {
    let intcode = &Intcode::from(string);
    (12..100).cartesian_product(2..100)
        .par_bridge()
        .flat_map(|(i, j)| {
            let mut intcode = intcode.clone();
            intcode.code[1] = i;
            intcode.code[2] = j;
            while intcode.execute() {}
            if intcode.code[0] == 19690720 {
                Some(PuzzleResult::USize(100 * i + j))
            } else {
                None
            }
        })
        .take_any(1)
        .find_first(|_| true)
        .unwrap_or_default()
}

// No example test: part 1 patches positions 1 and 2 with 1202, which the examples do not.
crate::aoc! {}
