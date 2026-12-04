use std::fmt::Debug;
use std::iter;
use std::str::FromStr;
use itertools::Itertools;
use rustc_hash::FxHashMap;
use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let machines = parse(string);
    let sum = machines.iter()
        .fold(0, |sum, machine|
            sum + machine.button_patterns
                .iter()
                .powerset()
                .map(|v| (v.len(), v.iter().fold(0, |a, &b| a ^ b)))
                .find(|&(_, x)| x == machine.lights)
                .unwrap()
                .0,
        );
    PuzzleResult::USize(sum)
}

pub fn part2(string: &str) -> PuzzleResult {
    let machines = parse(string);
    let sum = machines.iter()
        .fold(0, |sum, machine| {
        let powerset = machine.buttons
            .iter()
            .powerset()
            .filter(|v| !v.is_empty())
            .map(|v| {
                let output = v.iter().fold(vec![0; v[0].len()], |mut a, &x| {
                    for (i, val) in x.iter().enumerate() {
                        a[i] += val;
                    }
                    a
                });
                (output, v.len() as i64)
            })
            .chain(iter::once((vec![0; machine.buttons.iter().map(Vec::len).max().unwrap()], 0)))
            .collect_vec();
        let mut cache = FxHashMap::default();
        sum + solve(machine, machine.joltages.clone(), &powerset, &mut cache)
    });
    PuzzleResult::I64(sum)
}

fn solve(machine: &Machine, joltages: Vec<i32>, powerset: &Vec<(Vec<i32>, i64)>, cache: &mut FxHashMap<Vec<i32>, i64>) -> i64 {
    if cache.contains_key(&joltages) {
        return cache[&joltages];
    }
    if joltages.iter().all(|&x| x == 0) {
        return 0;
    }
    let mut result = i64::MAX;
    powerset
        .iter()
        .for_each(|(output, cost)| {
            if output.iter()
                .zip(joltages.iter())
                .all(|(&x, &y)| x <= y && x % 2 == y % 2) {
                let new_joltages = output.iter()
                    .zip(joltages.iter())
                    .map(|(x, y)| (y - x) / 2)
                    .collect_vec();
                let res = solve(machine, new_joltages, powerset, cache);
                if res != i64::MAX {
                    result = result.min(cost + (2 * res));
                }
            }
        });
    cache.insert(joltages, result);
    result
}

fn parse(string: &str) -> Machines {
    let mut machines = Vec::with_capacity(string.lines().count());
    string.lines()
        .for_each(|l| {
            let lights = l.chars()
                .skip(1)
                .take_while(|c| *c != ']')
                .enumerate()
                .map(|(i, c)| match c {
                    '#' => 1 << i,
                    _ => 0,
                })
                .fold(0, |acc, x| acc ^ x);
            let joltage_start = l.chars().find_position(|c| *c == '{').unwrap().0;
            let joltages = parse_vec(&l[(joltage_start + 1)..l.len() - 1]);
            let button_iter = l[(joltages.len() + 3)..joltage_start]
                .split_whitespace();
            let buttons = button_iter.clone()
                .map(|s| {
                    let pressed = parse_vec::<i32>(&s[1..s.len() - 1]);
                    let mut v = vec![0; joltages.len()];
                    for i in pressed {
                        v[i as usize] = 1;
                    }
                    v
                })
                .collect_vec();
            let button_patterns = button_iter
                .map(|s| {
                    parse_vec::<i32>(&s[1..s.len() - 1])
                        .iter()
                        .fold(0, |a, x| a ^ (1 << x))
                })
                .collect_vec();
            machines.push(Machine { buttons, button_patterns, joltages, lights });
        });
    machines
}

fn parse_vec<T>(string: &str) -> Vec<T>
where
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    string.split(",")
        .map(|d| d.parse::<T>().unwrap())
        .collect::<Vec<T>>()
}

type Machines = Vec<Machine>;

#[derive(Debug, Eq, PartialEq)]
struct Machine {
    buttons: Vec<Vec<i32>>,
    button_patterns: Vec<i32>,
    joltages: Vec<i32>,
    lights: i32,
}

const EXAMPLE: &str = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
";

crate::aoc! {
    part1 { EXAMPLE => 7 }
}
