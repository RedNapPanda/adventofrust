use std::collections::VecDeque;
use rustc_hash::FxHashSet;
use crate::PuzzleResult;
use crate::utils::structures::grid::Grid;
use crate::utils::structures::node::Node;

pub fn part1(string: &str) -> PuzzleResult {
    let (_, queue) = parse(string);
    PuzzleResult::USize(queue.len())
}

pub fn part2(string: &str) -> PuzzleResult {
    let mut count = 0;
    let (mut grid, mut queue) = parse(string);
    while let Some(node) = queue.pop_front() {
        if let Some(v) = grid.get(&node) && !(&0..&4).contains(&v) {
            continue;
        }
        grid.neighbors_all(&node)
            .iter()
            .for_each(|n| {
                if let Some(c) = grid.get_mut(n) {
                    *c -= 1;
                    queue.push_back(n.clone())
                }
            });
        count += 1;
        grid.set(&node, -1);
    }
    PuzzleResult::I32(count)
}

fn parse(value: &str) -> (Grid<i32>, VecDeque<Node<i64>>) {
    let height = value.lines().count();
    let width = value.lines().take(1).next().unwrap().len();
    let mut grid = Grid::with_dimensions(height, width);
    let mut queue = VecDeque::new();
    let mut seen = FxHashSet::default();
    value.lines()
        .enumerate()
        .for_each(|(y, r)| {
            r.chars()
                .enumerate()
                .for_each(|(x, c)| {
                    let v = match c {
                        '@' => 0,
                        _ => -1,
                    };
                    grid.set(&Node { x: x as i64, y: y as i64 }, v)
                })
        });
    (0..grid.height()).for_each(|y| {
        (0..grid.width()).for_each(|x| {
            let node = Node::new(x as i64, y as i64);
            if seen.contains(&node) || grid.get(&node).unwrap_or(&-1) < &0 {
                return;
            }
            let count = grid.neighbors_all(&node)
                .iter()
                .filter(|&n| *grid.get(n).unwrap_or(&-1) > -1)
                .count();
            grid.set(&node, count as i32);
            if count < 4 {
                queue.push_back(node.clone());
                seen.insert(node);
            }
        })
    });
    (grid, queue)
}

const EXAMPLE: &str = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

crate::aoc! {
    part1 { EXAMPLE => 13 }
}
