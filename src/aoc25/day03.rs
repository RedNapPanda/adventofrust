use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let sum = string.lines()
        .map(|line| battery(line, 2))
        .sum();
    PuzzleResult::U64(sum)
}

pub fn part2(string: &str) -> PuzzleResult {
    let sum = string.lines()
        .map(|line| battery(line, 12))
        .sum();
    PuzzleResult::U64(sum)
}

fn battery(line: &str, n: usize) -> u64 {
    let mut stack = Vec::<u64>::with_capacity(line.chars().count());
    line.chars()
        .enumerate()
        .for_each(|(i, c)| {
            let len = line.len();
            let x = c.to_digit(10).unwrap() as u64;
            while !stack.is_empty() && &x > stack.last().unwrap() && (stack.len() + len - i) > n {
                stack.pop();
            }
            if stack.len() < n {
                stack.push(x);
            }
        });
    stack.iter()
        .rev()
        .enumerate()
        .map(|(i, x)| x * 10u64.pow(i as u32))
        .sum::<u64>()
}

const EXAMPLE: &str = "\
987654321111111
811111111111119
234234234234278
818181911112111
";

crate::aoc! {
    part1 { EXAMPLE => 357 }
}
