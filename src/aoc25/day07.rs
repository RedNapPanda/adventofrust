use std::collections::VecDeque;
use rustc_hash::{FxHashMap, FxHashSet};
use crate::PuzzleResult;
use crate::utils::structures::grid::Grid;
use crate::utils::structures::node::Node;

pub fn part1(string: &str) -> PuzzleResult {
    let (grid, start) = parse(string);
    let result = solve(&grid, start).0;
    PuzzleResult::USize(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let (grid, start) = parse(string);
    let result = solve(&grid, start).1.iter().sum();
    PuzzleResult::USize(result)
}

fn solve(grid: &Grid<char>, start: Node<i64>) -> (usize, Vec<usize>) {
    let mut splits = 0;
    let mut timelines = vec![0; grid.rows[0].len()];
    timelines[start.x as usize] = 1;
    grid.enumerate()
        .filter(|(_, c)| *c == &'^')
        .for_each(|(node, &c)| {
            if c == '^' {
                let i = node.x as usize;
                let r = timelines[i];
                if r > 0 {
                    timelines[i] = 0;
                    splits += 1;
                    timelines[i-1] += r;
                    timelines[i+1] += r;
                }
            }
        });
    (splits, timelines)
}

fn parse(string: &str) -> (Grid<char>, Node<i64>) {
    let grid = Grid::from(string);
    let x = grid.rows[0].iter().position(|&c| c == 'S').unwrap() as i64;
    (grid, Node::new(x, 0))
}

pub fn _old_part1(string: &str) -> PuzzleResult {
    let (grid, start) = parse(string);
    let mut beams = VecDeque::from([start]);
    let mut seen = FxHashSet::default();
    let mut splits = 0;
    while let Some(node) = beams.pop_front() {
        if seen.contains(&node) {
            continue
        }
        if let Some(c) = grid.get(&node) {
            match c {
                '^' => {
                    beams.push_back(node.left());
                    beams.push_back(node.right());
                    splits += 1;
                },
                _ => beams.push_back(node.down()),
            }
        }
        seen.insert(node);
    }
    PuzzleResult::I32(splits)
}

pub fn _old_part2(string: &str) -> PuzzleResult {
    let (grid, start) = parse(string);
    let mut cache = FxHashMap::default();
    let timelines = _p2_recursive(&grid, &mut cache, (start.x, start.y));
    PuzzleResult::I64(timelines)
}

fn _p2_recursive(grid: &Grid<char>, cache: &mut FxHashMap<(i64, i64), i64>, xy: (i64, i64)) -> i64 {
    let node = Node::from(xy);
    if cache.contains_key(&xy) {
        return *cache.get(&xy).unwrap();
    }
    let mut sum = 0;
    if let Some(c) = grid.get(&node) {
        match c {
            '^' => {
                let left = node.left();
                let right = node.right();
                sum += _p2_recursive(grid, cache, (left.x, left.y));
                sum += _p2_recursive(grid, cache, (right.x, right.y));
            },
            _ => {
                let down = node.down();
                sum += _p2_recursive(grid, cache, (down.x, down.y));
            },
        }
    }
    if xy.1 == (grid.height() - 1) as i64 {
        sum += 1;
    }
    cache.insert(xy, sum);
    sum
}

const EXAMPLE: &str = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............
";

crate::aoc! {
    part1 { EXAMPLE => 21 }
}
