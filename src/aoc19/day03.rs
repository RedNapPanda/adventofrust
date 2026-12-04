use crate::PuzzleResult;
use rustc_hash::{FxHashMap, FxHashSet};
use crate::utils::structures::node::Node;

// TODO: optimize
pub fn part1(string: &str) -> PuzzleResult {
    let (a_directions, b_directions) = string.split_once("\n").unwrap();
    let mut seen = FxHashSet::default();
    let mut pos = Node::<i64>::new(0, 0);
    let mut closest = None;
    a_directions.split(",")
        .for_each(|d| {
            let dir = match &d[0..1] {
                "R" => Node::new(0, 1),
                "L" => Node::new(0, -1),
                "U" => Node::new(-1, 0),
                "D" => Node::new(1, 0),
                _ => panic!("Unknown direction prefix: {}", d),
            };
            for _ in 0..d[1..].trim_end().parse::<i64>().unwrap() {
                pos += &dir;
                seen.insert(pos.clone());
            }
        });
    pos = Node::<i64>::new(0, 0);
    b_directions.split(",")
        .for_each(|d| {
            let dir = match &d[0..1] {
                "R" => Node::new(0, 1),
                "L" => Node::new(0, -1),
                "U" => Node::new(-1, 0),
                "D" => Node::new(1, 0),
                _ => panic!("Unknown direction prefix: {}", d),
            };
            for _ in 0..d[1..].trim_end().parse::<i64>().unwrap() {
                pos += &dir;
                if seen.contains(&pos) {
                    let dist = pos.x.abs() + pos.y.abs();
                    if closest.is_none_or(|n| n > dist) {
                        closest = Some(dist);
                    }
                }
            }
        });
    PuzzleResult::I64(closest.unwrap())
}

pub fn part2(string: &str) -> PuzzleResult {
    let (a_directions, b_directions) = string.split_once("\n").unwrap();
    let mut seen = FxHashMap::default();
    let mut pos = Node::<i64>::new(0, 0);
    let mut least_steps = None;
    let mut steps = 0;
    a_directions.split(",")
        .for_each(|d| {
            let dir = match &d[0..1] {
                "R" => Node::new(0, 1),
                "L" => Node::new(0, -1),
                "U" => Node::new(-1, 0),
                "D" => Node::new(1, 0),
                _ => panic!("Unknown direction prefix: {}", d),
            };
            for _ in 0..d[1..].trim_end().parse::<i64>().unwrap() {
                steps += 1;
                pos += &dir;
                seen.insert(pos.clone(), steps);
            }
        });
    pos = Node::<i64>::new(0, 0);
    steps = 0;
    b_directions.split(",")
        .for_each(|d| {
            let dir = match &d[0..1] {
                "R" => Node::new(0, 1),
                "L" => Node::new(0, -1),
                "U" => Node::new(-1, 0),
                "D" => Node::new(1, 0),
                _ => panic!("Unknown direction prefix: {}", d),
            };
            for _ in 0..d[1..].trim_end().parse::<i64>().unwrap() {
                steps += 1;
                pos += &dir;
                if let Some(a_steps) = seen.get(&pos) {
                    let dist = steps + a_steps;
                    if least_steps.is_none_or(|n| n > dist) {
                        least_steps = Some(dist);
                    }
                }
            }
        });
    PuzzleResult::I64(least_steps.unwrap())
}

const EXAMPLE: &str = "\
R75,D30,R83,U83,L12,D49,R71,U7,L72
U62,R66,U55,R34,D71,R55,D58,R83
";

crate::aoc! {
    part1 { EXAMPLE => 159 }
}
