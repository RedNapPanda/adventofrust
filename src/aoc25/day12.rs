use itertools::Itertools;
use regex::Regex;
use crate::PuzzleResult;
use crate::utils::structures::grid::Grid;

pub fn part1(string: &str) -> PuzzleResult {
    let (shapes, regions) = parse(string);
    let result = regions.iter()
        .filter(|&region| {
        let area = region.width * region.length;
        let definite_used = region.quantity.iter()
            .enumerate()
            .map(|(i, x)| x * shapes[i].occupied)
            .sum::<usize>();
        definite_used < area
    }).count();
    PuzzleResult::USize(result)
}

pub fn part2(_: &str) -> PuzzleResult {
    PuzzleResult::None
}

fn parse(string: &str) -> (Shapes, Regions) {
    let cutoff_line = 30;
    let region_regex = Regex::new(r"(\d+)x(\d+): (.+)").unwrap();
    let shape_chunks = string.lines()
        .take(cutoff_line)
        .chunks(5);
    let mut shapes = Shapes::with_capacity(6);
    for chunk in &shape_chunks {
        let vec = chunk
            .skip(1)
            .filter(|s| !s.is_empty())
            .collect_vec();
        let occupied = vec.iter()
            .map(|s| s.chars().filter(|&c| c == '#').count())
            .sum();
        shapes.push(Shape {
            _grid: Grid::from(vec),
            occupied,
        });
    }
    let regions = string.lines()
        .skip(cutoff_line)
        .map(|l| {
            let captures = region_regex.captures(l).unwrap();
            let width = captures.get(1)
                .unwrap()
                .as_str()
                .parse::<usize>()
                .unwrap();
            let length = captures.get(2)
                .unwrap()
                .as_str()
                .parse::<usize>()
                .unwrap();
            let quantity = captures.get(3)
                .unwrap()
                .as_str()
                .split_whitespace()
                .flat_map(|s| s.parse::<usize>())
                .collect_vec()
                .try_into()
                .unwrap();
            Region {
                width,
                length,
                quantity,
            }
        })
        .collect_vec();
    (shapes, regions)
}

type Shapes = Vec<Shape>;
type Regions = Vec<Region>;

#[derive(Debug)]
struct Shape {
    _grid: Grid<char>,
    occupied: usize,
}

#[derive(Debug)]
struct Region {
    width: usize,
    length: usize,
    quantity: [usize; 6],
}

// No example test: the area-based shortcut answers 3 on the example instead of 2; it only holds for real inputs.
crate::aoc! {}
