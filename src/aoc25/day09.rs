use std::cmp::Ordering;
use std::slice::Iter;
use itertools::{CircularTupleWindows, Itertools};
use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let result = parse(string)
        .into_iter()
        .tuple_combinations()
        .map(|t: (Point, Point)| Rect::from(t))
        .sorted()
        .next()
        .unwrap()
        .area();
    PuzzleResult::I64(result)
}

pub fn part2(string: &str) -> PuzzleResult {
    let mut result = 0;
    let points = parse(string);
    let points_paired = points.iter().circular_tuple_windows::<(&Point, &Point)>();
    points.iter()
        .take(points.len() - 1)
        .enumerate()
        .for_each(|(i, p1)| {
            points.iter()
                .skip(i + 1)
                .for_each(|p2| {
                    let rect = Rect(*p1, *p2);
                    let area = rect.area();
                    if area > result && !rect.intersects(&mut points_paired.clone()) {
                        result = area;
                    }
                });
        });

    PuzzleResult::I64(result)
}

fn parse(string: &str) -> Vec<Point> {
    string.lines()
        .map(|l| {
            let v = l.split(",")
                .flat_map(|s| s.parse())
                .collect::<Vec<i64>>();
            Point {
                x: v[0],
                y: v[1],
            }
        })
        .collect()
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Debug, Eq, PartialEq)]
struct Rect(Point, Point);

impl Rect {
    fn area(&self) -> i64 {
        (1 + self.max_x() - self.min_x()) * (1 + self.max_y() - self.min_y()).abs()
    }

    fn min_x(&self) -> i64 {
        self.0.x.min(self.1.x)
    }

    fn max_x(&self) -> i64 {
        self.0.x.max(self.1.x)
    }

    fn min_y(&self) -> i64 {
        self.0.y.min(self.1.y)
    }

    fn max_y(&self) -> i64 {
        self.0.y.max(self.1.y)
    }

    fn intersect(&self, other: &Rect) -> bool {
        self.min_y() < other.max_y()
            && self.max_y() > other.min_y()
            && self.min_x() < other.max_x()
            && self.max_x() > other.min_x()
    }

    fn intersects<'a>(&self, points: &mut CircularTupleWindows<Iter<'a, Point>, (&'a Point, &'a Point)>) -> bool {
            points.any(|(p1, p2)| {
                self.intersect(&Rect(*p1, *p2))
            })
    }
}

impl From<(Point, Point)> for Rect {
    fn from(value: (Point, Point)) -> Self {
        Self(value.0, value.1)
    }
}

impl Ord for Rect {
    fn cmp(&self, other: &Self) -> Ordering {
        other.area().cmp(&self.area())
    }
}

impl PartialOrd for Rect {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const EXAMPLE: &str = "\
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
";

crate::aoc! {
    part1 { EXAMPLE => 50 }
}
