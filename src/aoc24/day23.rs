use crate::PuzzleResult;
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::BTreeSet;

pub fn part1(string: &str) -> PuzzleResult {
    let connections = build_connections(string);
    let mut seen = FxHashSet::default();
    let mut count = 0;
    for (comp1, comp_connections) in &connections {
        for comp2 in comp_connections {
            for comp3 in comp_connections.intersection(connections.get(comp2).unwrap()) {
                if comp1.starts_with("t") || comp2.starts_with("t") || comp3.starts_with("t") {
                    let mut vec = vec![comp1.clone(), comp2.clone(), comp3.clone()];
                    vec.sort();
                    if !seen.insert(vec) {
                        continue;
                    }
                    count += 1;
                }
            }
        }
    }
    PuzzleResult::I32(count)
}

pub fn part2(string: &str) -> PuzzleResult {
    let connections = build_connections(string);
    let mut seen = BTreeSet::default();
    let mut largest = BTreeSet::new();
    for c in connections.keys() {
        if seen.contains(c) {
            continue;
        }
        // forgot to add the key to the set for the search lol
        let mut set = connections.get(c).unwrap().clone();
        set.insert(c.clone());
        let result = bron_kerbosch(&connections, set);
        if result.len() > largest.len() {
            largest = result.clone();
        }
        seen.extend(result);
    }
    PuzzleResult::String(largest.iter().sorted().join(","))
}

fn build_connections(string: &str) -> FxHashMap<String, BTreeSet<String>> {
    let mut connections = FxHashMap::<String, BTreeSet<String>>::default();
    string.lines()
        .flat_map(|line|
            line.split_once('-')
                .map(|(s1, s2)| (s1.to_string(), s2.to_string())))
        .for_each(|(a, b)| {
            connections.entry(a.clone()).or_insert_with(BTreeSet::default).insert(b.clone());
            connections.entry(b).or_insert_with(BTreeSet::default).insert(a);
        });
    connections
}

fn bron_kerbosch(connections: &FxHashMap<String, BTreeSet<String>>, remaining: BTreeSet<String>) -> BTreeSet<String> {
    let mut stack = vec![(BTreeSet::default(), remaining, BTreeSet::default())];
    while let Some((mut result, mut remaining, mut seen)) = stack.pop() {
        if remaining.is_empty() && seen.is_empty() {
            return result;
        }
        if let Some(c) = remaining.pop_first() {
            let n = connections.get(&c).unwrap();
            let p_intersection_n = remaining.intersection(n).cloned().collect::<BTreeSet<_>>();
            let x_intersection_n = seen.intersection(n).cloned().collect::<BTreeSet<_>>();
            seen.insert(c.clone());
            result.insert(c.clone());
            stack.push((result.clone(), remaining, seen));
            stack.push((result, p_intersection_n, x_intersection_n));
        }
    }
    BTreeSet::default()
}

const EXAMPLE: &str = "\
kh-tc
qp-kh
de-cg
ka-co
yn-aq
qp-ub
cg-tb
vc-aq
tb-ka
wh-tc
yn-cg
kh-ub
ta-co
de-co
tc-td
tb-wq
wh-td
ta-ka
td-qp
aq-cg
wq-ub
ub-vc
de-ta
wq-aq
wq-vc
wh-yn
ka-de
kh-ta
co-tc
wh-qp
tb-vc
td-yn
";

crate::aoc! {
    part1 { EXAMPLE => 7 }
}
