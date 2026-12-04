use crate::utils::structures::grid::Grid;
use crate::utils::structures::node::Node;
use crate::PuzzleResult;
use itertools::Itertools;
use std::collections::HashSet;

pub fn part1(string: &str) -> PuzzleResult {
    let grid = &Grid::usize(string);
    let result = get_trail_heads(grid)
        .iter()
        .map(|trail_head| solve(grid, trail_head, false))
        .sum::<i64>();
    PuzzleResult::I64(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let grid = &Grid::usize(string);
    let result = get_trail_heads(grid)
        .iter()
        .map(|trail_head| solve(grid, trail_head, true))
        .sum::<i64>();
    PuzzleResult::I64(result)
}

fn solve(grid: &Grid<usize>, trail_head: &Node<i64>, part2: bool) -> i64 {
    let mut count = 0;
    let mut seen = HashSet::new();
    let mut stack = Vec::new();
    stack.push(trail_head.clone());
    while let Some(pos) = stack.pop() {
        if !part2 && !seen.insert(pos.clone()) {
            continue;
        }
        let cur = *grid.get(&pos).unwrap_or(&0);
        if cur == 9 {
            count += 1;
            continue;
        }
        walk(grid, &mut stack, pos, cur);
    }
    count
}

fn get_trail_heads(grid: &Grid<usize>) -> Vec<Node<i64>> {
    grid.enumerate()
        .filter_map(|(p, x)| match x {
            0 => Some(p),
            _ => None,
        })
        .collect_vec()
}

fn walk(grid: &Grid<usize>, stack: &mut Vec<Node<i64>>, pos: Node<i64>, cur: usize) {
    for p in [pos.left(), pos.right(), pos.up(), pos.down()] {
        if let Some(&next) = grid.get(&p) {
            if next > cur && next - cur == 1 {
                stack.push(p);
            }
        }
    }
}

const EXAMPLE: &str = "\
89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732
";

crate::aoc! {
    part1 { EXAMPLE => 36 }
}
