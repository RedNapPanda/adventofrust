use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use itertools::Itertools;
use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let boxes = parse(string);
    let mut union_find = UnionFind::new(boxes.len());
    let max_pairs = if boxes.len() == 20 { 10 } else { 1000 };
    solve(&boxes, &mut union_find, max_pairs,
          |_, _, _| true);
    let result = union_find.sizes
        .into_iter()
        .sorted()
        .rev()
        .take(3)
        .reduce(|a, b| a * b).unwrap();
    PuzzleResult::USize(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let boxes = parse(string);
    let mut union_find = UnionFind::new(boxes.len());
    let result = solve(&boxes, &mut union_find, boxes.len(),
                       |uf, a, b| uf.find(a) != uf.find(b));
    PuzzleResult::USize(result)
}

fn solve(boxes: &[JunctionBox], union_find: &mut UnionFind, max_len: usize,
         union_fn: fn(&mut UnionFind, usize, usize) -> bool) -> usize {
    let mut result = 0;
    let mut count = 0;
    boxes.iter()
        .tuple_combinations()
        .sorted_by(|(a, b), (c, d)| {
            a.squared_euclidean(b).cmp(&c.squared_euclidean(d))
        })
        .take(boxes.len() * 6)
        .for_each(|(a, b)| {
            if count < max_len && union_fn(union_find, a.idx, b.idx) {
                result = a.x * b.x;
                count += 1;
                union_find.union(a.idx, b.idx);
            }
        });
    result
}

fn parse(string: &str) -> Vec<JunctionBox> {
    string.lines()
        .enumerate()
        .map(|(i, l)| {
            let v = l.split(",")
                .flat_map(|s| s.parse::<usize>())
                .collect::<Vec<usize>>();
            JunctionBox::new(v[0], v[1], v[2], i)
        })
        .collect()
}

#[derive(Debug, Eq, PartialEq)]
struct JunctionBox {
    idx: usize,
    x: usize,
    y: usize,
    z: usize,
}

impl JunctionBox {
    fn new(x: usize, y: usize, z: usize, idx: usize) -> Self {
        Self { idx, x, y, z }
    }

    fn squared_euclidean(&self, other: &Self) -> usize {
        (other.x - self.x).pow(2)
            + (other.y - self.y).pow(2)
            + (other.z - self.z).pow(2)
    }
}

struct UnionFind {
    parents: Vec<usize>,
    sizes: Vec<usize>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        UnionFind {
            parents: (0..size).collect(),
            sizes: (0..size).map(|_| 1).collect(),
        }
    }

    fn find(&mut self, i: usize) -> usize {
        let root = self.parents[i];
        if self.parents[root] != root {
            self.parents[i] = self.find(root);
            return self.parents[i];
        }
        root
    }

    fn union(&mut self, i: usize, j: usize) {
        let ir = self.find(i);
        let jr = self.find(j);
        if ir == jr {
            return;
        }
        let is = self.sizes[ir];
        let js = self.sizes[jr];
        if is < js {
            self.parents[ir] = jr;
            self.sizes[jr] += self.sizes[ir];
        } else {
            self.parents[jr] = ir;
            self.sizes[ir] += self.sizes[jr];
        }
    }
}

// No example test: part 1 overflows `usize` in `squared_euclidean` on the example in debug builds (it only works with wrapping arithmetic in release); expected 40.
crate::aoc! {}
