use crate::utils::algo::astar::astar;
use crate::utils::algo::PathResult;
use crate::utils::structures::grid::Grid;
use crate::utils::structures::node::Node;
use crate::PuzzleResult;
use itertools::Itertools;
use std::ops::Range;

pub fn part1(string: &str) -> PuzzleResult {
    let lines = &string.lines().collect_vec();
    let size = 71;
    let cutoff = 1024;
    let mut grid = Grid::with_default(size, size, '.');
    set_walls(&mut grid, lines, 0..cutoff);
    if let Some(result) = scan(&grid, size) {
        return PuzzleResult::I32(result.cost);
    }
    PuzzleResult::None
}

pub fn part2(string: &str) -> PuzzleResult {
    let lines = string.lines().collect_vec();
    let size = 71;
    let cutoff = 1024;
    let mut left = cutoff;
    let mut right = lines.len();
    let mut midpoint = cutoff + ((lines.len() - cutoff) / 2);
    let mut grid = Grid::with_default(size, size, '.');
    let mut first = None;
    while left < midpoint && midpoint < right {
        grid.reset('.');
        set_walls(&mut grid, &lines, 0..midpoint);
        if scan(&grid, size).is_some() {
            left = midpoint;
            midpoint += (right - midpoint) / 2;
        } else {
            if first.is_none_or(|v| v > midpoint) {
                first = Some(midpoint);
            }
            right = midpoint;
            midpoint = left + (midpoint - left) / 2;
        }
    }
    PuzzleResult::String(lines[first.unwrap() - 1].to_string())
}

fn set_walls(grid: &mut Grid<char>, lines: &Vec<&str>, range: Range<usize>) {
    for line in lines[range].iter() {
        if let Some(pos) = line
            .split_once(',')
            .map(|(c, r)| (r.parse::<i64>().unwrap(), c.parse::<i64>().unwrap()))
        {
            grid.set(&Node::from(pos), '#');
        }
    }
}

fn scan(grid: &Grid<char>, size: usize) -> Option<PathResult<Node<i64>, i32>> {
    astar(
        &Node::new(0, 0),
        |node| {
            grid.neighbors_cardinal(node)
                .into_iter()
                .filter(|node| grid.get(node).is_some_and(|&c| c == '.'))
        },
        |_, _| 1,
        |_, _| 0,
        |node| node.y == (size - 1) as i64 && node.x == (size - 1) as i64,
        false,
    )
}

// No example test: the solution hardcodes the 71x71 grid and 1024 bytes; the example uses 7x7 and 12.
crate::aoc! {}
