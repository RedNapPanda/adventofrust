use crate::utils::structures::grid::Grid;
use crate::utils::structures::node::Node;
use crate::PuzzleResult;
use itertools::Itertools;
use std::collections::HashSet;
use std::fmt::{Display, Formatter, Write};

pub fn part1(string: &str) -> PuzzleResult {
    let (mut grid, movements) = parse(string, false);
    walk_robot(&mut grid, &movements, 'O')
}

pub fn part2(string: &str) -> PuzzleResult {
    let (mut grid, movements) = parse(string, true);
    walk_robot(&mut grid, &movements, '[')
}

fn parse(string: &str, part2: bool) -> (Grid<char>, Vec<Direction>) {
    let (grid_lines, movements) = string.split_once("\n\n").unwrap();
    let grid = if !part2 {
        Grid::from(grid_lines)
    } else {
        let rows = grid_lines
            .lines()
            .map(|s| {
                s.chars()
                    .flat_map(|c| match c {
                        '#' => ['#', '#'],
                        'O' => ['[', ']'],
                        '@' => ['@', '.'],
                        '.' => ['.', '.'],
                        _ => panic!("`{}` is invalid", s),
                    })
                    .collect_vec()
            })
            .collect_vec();
        Grid { rows }
    };
    let movements = movements
        .lines()
        .flat_map(|s| s.chars().map(Direction::from))
        .collect_vec();
    (grid, movements)
}

// TODO: port to direction.rs
#[derive(Debug)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Display for Direction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Direction::Left => f.write_char('<'),
            Direction::Right => f.write_char('>'),
            Direction::Up => f.write_char('^'),
            Direction::Down => f.write_char('V'),
        }
    }
}

impl Direction {
    fn vector(&self) -> Node<i64> {
        match self {
            Direction::Left => Node { x: -1, y: 0 },
            Direction::Right => Node { x: 1, y: 0 },
            Direction::Up => Node { x: 0, y: -1 },
            Direction::Down => Node { x: 0, y: 1 },
        }
    }
}

impl From<char> for Direction {
    fn from(c: char) -> Self {
        match c {
            '<' => Direction::Left,
            '>' => Direction::Right,
            '^' => Direction::Up,
            'v' => Direction::Down,
            _ => panic!("`{}` is invalid", c),
        }
    }
}
fn walk_robot(
    grid: &mut Grid<char>, movements: &Vec<Direction>, box_char: char) -> PuzzleResult {
    let mut robot = find_robot(grid);
    for movement in movements {
        shift_boxes(grid, &mut robot, movement);
    }
    let result = grid.enumerate()
        .filter_map(|(point, &c)| if c == box_char { Some(point) } else { None })
        .map(|pos| pos.y * 100 + pos.x)
        .sum();
    PuzzleResult::I64(result)
}

fn find_robot(
    grid: &Grid<char>) -> Node<i64> {
    grid.enumerate()
        .find_map(|(point, char)| match char {
            '@' => Some(point),
            _ => None,
        })
        .unwrap()
}

fn shift_boxes(
    grid: &mut Grid<char>, robot: &mut Node<i64>, movement: &Direction) {
    let (can_push, stack_opt) = boxes_to_move(grid, movement, robot);
    if !can_push {
        return;
    }
    if let Some(mut stack) = stack_opt {
        stack.insert((robot.clone(), robot.clone() + movement.vector()));
        stack
            .iter()
            .sorted_unstable_by(|a, b| match movement {
                Direction::Left => a.0.x.cmp(&b.0.x),
                Direction::Right => b.0.x.cmp(&a.0.x),
                Direction::Up => a.0.y.cmp(&b.0.y),
                Direction::Down => b.0.y.cmp(&a.0.y),
            })
            .for_each(|(from, to)| {
                let tmp = *grid.get(to).unwrap();
                grid.set(to, *grid.get(from).unwrap());
                grid.set(from, tmp);
            });
        *robot += movement.vector();
    }
}

type StackResult = Option<HashSet<(Node<i64>, Node<i64>)>>;
fn boxes_to_move(
    grid: &mut Grid<char>,
    direction: &Direction,
    pos: &Node<i64>,
) -> (bool, StackResult) {
    const INVALID: (bool, StackResult) = (false, None);
    if grid.get(pos).is_none_or(|&c| c == '#') {
        return INVALID;
    }
    let mut stack = HashSet::new();
    let vector = direction.vector();
    let next = pos + &vector;
    let next_char = grid.get(&next);
    match next_char {
        Some('O') => {
            let (can_push, next_stack) = boxes_to_move(grid, direction, &next);
            if !can_push {
                return INVALID;
            }
            if let Some(list) = next_stack {
                stack.extend(list);
            }
            stack.insert((next.clone(), next + &vector));
        }
        Some('[') | Some(']') => match direction {
            Direction::Left | Direction::Right => {
                let other_half = &next + &vector;
                let after_box = &other_half + &vector;
                let (push_half, half_boxes) = boxes_to_move(grid, direction, &other_half);
                if !push_half {
                    return INVALID;
                }
                if let Some(list) = half_boxes {
                    stack.extend(list);
                }
                stack.insert((other_half.clone(), after_box));
                stack.insert((next.clone(), other_half.clone()));
            }
            Direction::Up | Direction::Down => {
                let mut other_half = next.right();
                if let Some(']') = next_char {
                    other_half = next.left();
                }
                let after_half = &next + &vector;
                let after_other = &other_half + &vector;
                let (push_half, half_boxes) = boxes_to_move(grid, direction, &next);
                let (push_other, other_boxes) = boxes_to_move(grid, direction, &other_half);
                if !push_half || !push_other {
                    return INVALID;
                }
                if let Some(list) = half_boxes {
                    stack.extend(list);
                }
                if let Some(list) = other_boxes {
                    stack.extend(list);
                }
                stack.insert((other_half.clone(), after_other.clone()));
                stack.insert((next.clone(), after_half.clone()));
            }
        },
        Some('.') => return (true, Some(stack)),
        _ => return INVALID,
    }
    (true, Some(stack))
}

const EXAMPLE: &str = "\
##########
#..O..O.O#
#......O.#
#.OO..O.O#
#..O@..O.#
#O#..O...#
#O..O..O.#
#.OO.O.OO#
#....O...#
##########

<vv>^<v^>v>^vv^v>v<>v^v<v<^vv<<<^><<><>>v<vvv<>^v^>^<<<><<v<<<v^vv^v>^
vvv<<^>^v^^><<>>><>^<<><^vv^^<>vvv<>><^^v>^>vv<>v<<<<v<^v>^<^^>>>^<v<v
><>vv>v^v^<>><>>>><^^>vv>v<^^^>>v^v^<^^>v^^>v^<^v>v<>>v^v^<v>v^^<^^vv<
<<v<^>>^^^^>>>v^<>vvv^><v<<<>^^^vv^<vvv>^>v<^^^^v<>^>vvvv><>>v^<<^^^^^
^><^><>>><>^^<<^^v>>><^<v>^<vv>>v>>>^v><>^v><<<<v>>v<v<v>vvv>^<><<>^><
^>><>^v<><^vvv<^^<><v<<<<<><^v<<<><<<^^<v<^^^><^>>^<v^><<<^>>^v<v^v<v^
>^>>^v>vv>^<<^v<>><<><<v<<v><>v<^vv<<<>^^v^>^^>>><<^v>>v^v><^^>>^<>vv^
<><^^>^^^<><vvvvv^v<v<<>^v<v>v<<^><<><<><<<^^<<<^<<>><<><^^^>^^<>^>v<>
^^>vv<^v^v<vv>^<><v<^v>^^^>>>^^vvv^>vvv<>>>^<^>>>>>^<<^v>^vvv<>^<><<v>
v^^>>><<^^<>>^v^<v^vv<>v^<<>^<^v^v><^<<<><<^<v><v<>vv>>v><v^<vv<>v^<<^
";

crate::aoc! {
    part1 { EXAMPLE => 10092 }
}
