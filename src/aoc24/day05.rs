use crate::PuzzleResult;
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::str::Split;

pub fn part1(string: &str) -> PuzzleResult {
    let (graph, updates) = &build_graph(string);
    let result = filter_updates(graph, updates, false)
        .map(|(mut update, len)| {
            update
                .nth(len / 2)
                .map_or(0, |s| s.parse::<i64>().unwrap_or(0))
        })
        .sum::<i64>();
    PuzzleResult::I64(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let (graph, updates) = &build_graph(string);
    let result = filter_updates(graph, updates, true)
        .map(|(update, len)| {
            update
                .sorted_unstable_by(
                    |&a, &b| match graph.contains_key(a) && graph[a].contains(b) {
                        true => Ordering::Less,
                        _ => Ordering::Greater,
                    },
                )
                .nth(len / 2)
                .map_or(0, |s| s.parse::<i64>().unwrap_or(0))
        })
        .sum::<i64>();
    PuzzleResult::I64(result)
}

fn build_graph(string: &str) -> (FxHashMap<&str, FxHashSet<&str>>, Vec<&str>) {
    let lines = string.lines().collect_vec();
    let break_line = lines.iter().position(|l| l.is_empty()).unwrap();
    let mut graph = FxHashMap::default();
    lines[..break_line]
        .iter()
        .map(|rule| rule.split_once("|").unwrap())
        .for_each(|(first, second)| {
            graph
                .entry(first)
                .or_insert_with(FxHashSet::default)
                .insert(second);
        });
    (graph, lines[(break_line + 1)..].to_vec())
}

fn filter_updates<'a>(
    graph: &'a FxHashMap<&'a str, FxHashSet<&'a str>>,
    updates: &'a Vec<&str>,
    part2: bool,
) -> impl Iterator<Item=(Split<'a, &'a str>, usize)> + 'a {
    let mut seen = FxHashSet::default();
    updates
        .iter()
        .map(|update| {
            let split = update.split(",");
            (split.clone(), split.count())
        })
        .filter(
            move |(update, _)| match is_valid(graph, update.clone(), &mut seen) {
                v if part2 => !v,
                v => v,
            },
        )
}

fn is_valid<'a>(
    graph: &FxHashMap<&str, FxHashSet<&str>>,
    mut update: impl Iterator<Item=&'a str>,
    seen: &mut FxHashSet<&'a str>,
) -> bool {
    seen.clear();
    update.all(|page| {
        if !graph.contains_key(page) {
            seen.insert(page);
            return true;
        }
        let result = seen.iter().all(|&prev| !graph[page].contains(prev));
        seen.insert(page);
        result
    })
}

const EXAMPLE: &str = "\
47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47
";

crate::aoc! {
    part1 { EXAMPLE => 143 }
}
