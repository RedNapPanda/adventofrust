use crate::PuzzleResult;
use itertools::Itertools;

pub fn part1(string: &str) -> PuzzleResult {
    solve(string, false)
}

pub fn part2(string: &str) -> PuzzleResult {
    solve(string, true)
}

fn solve(string: &str, concat: bool) -> PuzzleResult {
    let result = string
        .lines()
        .map(|line| {
            let (target, nums) = line
                .split(":")
                .map(|split| split.trim())
                .collect_tuple()
                .unwrap();
            let target = target.parse::<i64>().unwrap();
            let nums = nums
                .split_whitespace()
                .map(|s| s.parse::<i64>().unwrap())
                .collect_vec();
            (target, nums)
        })
        .filter(|(target, nums)| is_possible(nums, *target, concat))
        .map(|(target, _)| target)
        .sum();
    PuzzleResult::I64(result)
}

fn is_possible(nums: &[i64], target: i64, concat: bool) -> bool {
    let i = match nums.len() {
        0 => return false,
        1 => return target == nums[0],
        x => x - 1,
    };
    let num = nums[i];
    if target % num == 0 && is_possible(&nums[..i], target / num, concat) {
        return true;
    }
    let ten_pow_digits = 10_i64.pow(num.ilog10() + 1);
    if concat
        && target % ten_pow_digits == num
        && is_possible(&nums[..i], target / ten_pow_digits, concat)
    {
        return true;
    }
    if target <= num {
        return false;
    }
    is_possible(&nums[..i], target - num, concat)
}
