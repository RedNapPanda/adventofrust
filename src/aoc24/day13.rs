use crate::utils::structures::node::Node;
use crate::PuzzleResult;
use itertools::Itertools;
use regex::Regex;
use std::collections::HashSet;

pub fn part1(string: &str) -> PuzzleResult {
    let claw_machines = claw_machines(string);
    play_all(&claw_machines, 0)
    /*
    ~120x slower than cramer's rule
        claw_machines
            .iter()
            .flat_map(|machine| {
                let seen = &mut HashSet::new();
                _dfs(machine, 0, 0, seen)
            })
            .sum()
     */
}

pub fn part2(string: &str) -> PuzzleResult {
    let claw_machines = claw_machines(string);
    play_all(&claw_machines, 10_000_000_000_000)
}

#[derive(Debug, Clone)]
struct ClawMachine {
    a_button: Node<i64>,
    b_button: Node<i64>,
    prize: Node<i64>,
}

impl ClawMachine {
    /*
    Cramer's
    |ax bx||a_count| = |x|
    |ay by||b_count| = |y|
    */
    fn cramers_rule(&self, shift: i64) -> i64 {
        let px = self.prize.y + shift;
        let py = self.prize.x + shift;
        let a = &self.a_button;
        let b = &self.b_button;
        let det = a.y * b.x - a.x * b.y; // determinant of matrix
        let a_count = (px * b.x - py * b.y) / det;
        let b_count = (py * a.y - px * a.x) / det;
        let x = a.y * a_count + b.y * b_count;
        let y = a.x * a_count + b.x * b_count;
        if px != x || py != y {
            return 0;
        }
        3 * a_count + b_count
    }

    fn _dfs(&self, a_count: i64, b_count: i64, seen: &mut HashSet<(i64, i64)>) -> Option<i64> {
        if !seen.insert((a_count, b_count)) {
            return None;
        }
        let px = self.a_button.y * a_count + self.b_button.y * b_count;
        let py = self.a_button.x * a_count + self.b_button.x * b_count;
        if px == self.prize.y && py == self.prize.x {
            return Some(a_count * 3 + b_count);
        }
        if a_count > 100 || b_count > 100 || px > self.prize.y || py > self.prize.x {
            return None;
        }
        let a_tokens = self._dfs(a_count + 1, b_count, seen);
        let b_tokens = self._dfs(a_count, b_count + 1, seen);
        a_tokens.or(b_tokens).min(b_tokens.or(a_tokens))
    }
}

fn claw_machines(string: &str) -> Vec<ClawMachine> {
    let regex: Regex = Regex::new(".+: X.(\\d+), Y.(\\d+)").unwrap();
    string
        .lines()
        .chunk_by(|l| !l.is_empty())
        .into_iter()
        .filter(|(b, _)| *b)
        .map(|(_, chunk)| {
            chunk
                .map(|l| {
                    regex
                        .captures(l)
                        .map(|c| {
                            Node::from((c[1].parse::<i64>().unwrap(), c[2].parse::<i64>().unwrap()))
                        })
                        .unwrap()
                })
                .collect_tuple::<(_, _, _)>()
                .map(|points| ClawMachine {
                    a_button: points.0,
                    b_button: points.1,
                    prize: points.2,
                })
                .unwrap()
        })
        .collect_vec()
}

fn play_all(claw_machines: &[ClawMachine], shift: i64) -> PuzzleResult {
    PuzzleResult::I64(claw_machines
        .iter()
        .map(|machine| machine.cramers_rule(shift))
        .sum())
}

const EXAMPLE: &str = "\
Button A: X+94, Y+34
Button B: X+22, Y+67
Prize: X=8400, Y=5400

Button A: X+26, Y+66
Button B: X+67, Y+21
Prize: X=12748, Y=12176

Button A: X+17, Y+86
Button B: X+84, Y+37
Prize: X=7870, Y=6450

Button A: X+69, Y+23
Button B: X+27, Y+71
Prize: X=18641, Y=10279
";

crate::aoc! {
    part1 { EXAMPLE => 480 }
}
