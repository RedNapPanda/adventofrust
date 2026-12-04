use crate::PuzzleResult;
use itertools::Itertools;
use regex::Regex;

pub fn part1(string: &str) -> PuzzleResult {
    let towel_designs = TowelDesigns::from(string);
    let regex = Regex::new(&format!("^({})*$", towel_designs.patterns.iter().join("|"))).unwrap();
    let result = towel_designs
        .designs
        .iter()
        .filter(|design| regex.is_match(design))
        .count();
    PuzzleResult::USize(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let towel_designs = TowelDesigns::from(string);
    let result = towel_designs
        .designs
        .iter()
        .map(|design| towel_designs.total_ways(design))
        .sum::<i64>();
    PuzzleResult::I64(result)
}

#[derive(Debug)]
struct TowelDesigns {
    patterns: Vec<String>,
    designs: Vec<String>,
}

impl TowelDesigns {
    fn total_ways(&self, design: &str) -> i64 {
        let mut matches = vec![0; design.len() + 1];
        matches[0] = 1;
        for i in 1..=design.len() {
            matches[i] = self
                .patterns
                .iter()
                .map(|s| {
                    let len = s.len();
                    if i >= len && s == &design[(i - len)..i] {
                        return matches[i - len];
                    }
                    0
                })
                .sum::<i64>();
        }
        matches[matches.len() - 1]
    }
}

impl From<&str> for TowelDesigns {
    fn from(value: &str) -> Self {
        let lines = value.lines().collect_vec();
        let available = lines[0]
            .split(", ")
            .map(|s| s.to_owned())
            .collect_vec();
        Self {
            patterns: available,
            designs: lines[2..]
                .iter()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect_vec(),
        }
    }
}

const EXAMPLE: &str = "\
r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb
";

crate::aoc! {
    part1 { EXAMPLE => 6 }
}
