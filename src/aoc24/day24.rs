use crate::PuzzleResult;
use itertools::Itertools;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use strum_macros::Display;

type Gate = (String, Op, String);

pub fn part1(string: &str) -> PuzzleResult {
    let (inputs, gates) = parse(string);
    let result = run_adder(&inputs, &gates);
    PuzzleResult::I64(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    // X XOR Y -> A
    // X AND Y -> B
    // Carry XOR A -> Z
    // Carry AND A -> C
    // B OR C -> Carry
    // x ^ y -> AND + XOR
    // x & y -> OR
    let (_inputs, gates) = parse(string);
    let broken_gates = gates.clone()
        .into_iter()
        .filter(|(c, (a, op, b))| {
            if a[1..] == *"00" || b[1..] == *"00" {
                return false;
            }
            // Z gates must follow an XOR op except the last bit as it's the carry bit
            let kz = c.starts_with("z");
            if op == &Op::XOR {
                let axy = a.starts_with("x") || a.starts_with("y");
                let bxy = b.starts_with("x") || b.starts_with("y");
                if axy || bxy {
                    // should be used in an AND
                    return !gates.iter().any(|(_, gate)| gate.1 == Op::AND && (gate.0 == *c || gate.2 == *c));
                }
                return !kz;
            } else if op == &Op::AND {
                // first AND is part of a half adder
                return !gates.iter().any(|(_, gate)| gate.1 == Op::OR && (gate.0 == *c || gate.2 == *c));
            }
            kz && *c != "z45"
        })
        .map(|(k, _)| k);
    PuzzleResult::String(broken_gates.sorted_unstable().join(","))
}

fn parse(string: &str) -> (FxHashMap<String, usize>, FxHashMap<String, Gate>) {
    let inputs = string.lines().take_while(|l| !l.is_empty())
        .map(|l| {
            let (wire, val) = l.split_once(": ").unwrap();
            (wire.to_string(), val.parse::<usize>().unwrap())
        })
        .collect::<FxHashMap<_, _>>();
    let wires = string.lines().skip(inputs.len() + 1)
        .map(|l| {
            // a OR b -> c
            let split = l.split(" ").collect_vec();
            (split[4].to_string(), (split[0].to_string(), Op::from(split[1]), split[2].to_string()))
        }).collect::<FxHashMap<_, _>>();
    (inputs, wires)
}

fn run_adder<'a>(inputs: &'a FxHashMap<String, usize>, gates: &'a FxHashMap<String, Gate>) -> i64 {
    let mut resolved = inputs.clone();
    let mut queue = gates.clone().into_iter().collect::<VecDeque<_>>();
    while let Some((c, (a, op, b))) = queue.pop_front() {
        if !resolved.contains_key(&a) || !resolved.contains_key(&b) {
            queue.push_back((c, (a, op, b)));
            continue;
        }
        let a = resolved.get(&a).unwrap();
        let b = resolved.get(&b).unwrap();
        match op {
            Op::AND => { resolved.insert(c, a & b); }
            Op::OR => { resolved.insert(c, a | b); }
            Op::XOR => { resolved.insert(c, a ^ b); }
        }
    }
    resolved
        .iter()
        .filter(|(k, _)| k.starts_with("z"))
        .sorted_unstable_by_key(|(k, _)| *k)
        .enumerate()
        .map(|(i, (_, &v))| v << i)
        .sum::<usize>() as i64
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Clone, Display)]
enum Op {
    AND,
    OR,
    XOR,
}

impl From<&str> for Op {
    fn from(s: &str) -> Self {
        match s {
            "AND" => Op::AND,
            "OR" => Op::OR,
            "XOR" => Op::XOR,
            _ => panic!("invalid op")
        }
    }
}

const EXAMPLE: &str = "\
x00: 1
x01: 1
x02: 1
y00: 0
y01: 1
y02: 0

x00 AND y00 -> z00
x01 XOR y01 -> z01
x02 OR y02 -> z02
";

crate::aoc! {
    part1 { EXAMPLE => 4 }
}
