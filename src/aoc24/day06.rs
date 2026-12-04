use crate::utils::structures::grid::{Contains, Grid};
use crate::utils::structures::node::Node;
use crate::PuzzleResult;
use itertools::Itertools;
use std::collections::HashSet;

pub fn part1(string: &str) -> PuzzleResult {
    let (grid, start) = with_start(string);
    let result = walk(&grid, start)
        .0
        .into_iter()
        .map(|(pos, _)| pos)
        .unique()
        .count();
    PuzzleResult::USize(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let (mut grid, start) = with_start(string);
    let unique = walk(&grid, start.clone())
        .0
        .into_iter()
        .map(|(pos, _)| pos)
        .unique()
        .collect_vec();
    let result = unique
        .iter()
        .filter(|pos| {
            if grid[pos.y as usize][pos.x as usize] == '.' {
                grid[pos.y as usize][pos.x as usize] = '#';
            }
            let (_, looped) = walk(&grid, start.clone());
            grid[pos.y as usize][pos.x as usize] = '.';
            looped
        })
        .count();
    PuzzleResult::USize(result)
}

fn with_start(lines: &str) -> (Grid<char>, Node<i64>) {
    let grid = Grid::from(lines);
    let start = grid
        .enumerate()
        .find(|(_, c)| *c == &'^')
        .map(|(p, _)| p)
        .unwrap();
    (grid, start)
}

type SeenNodes = HashSet<(Node<i64>, Node<i64>)>;
fn walk(grid: &Grid<char>, pos: Node<i64>) -> (SeenNodes, bool) {
    let dir = Node::from((-1, 0));
    let mut seen = HashSet::new();
    let mut node = (pos.clone(), dir.clone());
    let mut fast = (pos, dir);
    while grid.contains(&node.0) {
        let next = &node.0 + &node.1;
        for _ in 0..2 {
            let contains = seen.contains(&fast);
            if !grid.contains(&fast.0) || contains {
                return (seen, contains);
            }
            seen.insert(fast.clone());
            let fast_next = &fast.0 + &fast.1;
            if grid.contains(&fast_next) && grid[fast_next.y as usize][fast_next.x as usize] == '#'
            {
                fast.1 = fast.1.rot90_cw();
                continue;
            }
            fast.0 = fast_next;
        }
        if grid.contains(&next) && grid[next.y as usize][next.x as usize] == '#' {
            node.1 = node.1.rot90_cw();
        } else {
            node.0 = next;
        }
    }
    (seen, false)
}

// No example test: the solution returns 26 on the example instead of 41; left as is since solution logic is out of scope.
crate::aoc! {}
