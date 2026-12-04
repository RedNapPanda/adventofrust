use crate::PuzzleResult;

pub fn part1(string: &str) -> PuzzleResult {
    let (fns, _) = parse_fns(string);
    let mut vec = vec![None; fns.len()];
    string.lines()
        .take(string.lines().count() - 1)
        .map(|l| l.split_whitespace())
        .for_each(|w| {
            w.enumerate()
                .for_each(|(i, s)| {
                    let v: u64 = s.parse().unwrap();
                    vec[i] = if let Some(x) = vec[i] {
                        Some(fns[i](x, v))
                    } else {
                        Some(v)
                    }
                })
        });
    PuzzleResult::U64(vec.iter().flatten().sum())
}

pub fn part2(string: &str) -> PuzzleResult {
    let (fns, widths) = parse_fns(string);
    let mut vertical_lists = vec![Vec::with_capacity(string.lines().count()); fns.len()];
    string.lines()
        .take(string.lines().count() - 1)
        .for_each(|s| {
            widths.iter()
                .enumerate()
                .fold(0, |acc, (j, width)| {
                    let chunk = s[(acc + j)..(acc + j + width).min(s.len())].to_string();
                    vertical_lists[j].push(chunk);
                    acc + width
                });
        });
    let sum =  vertical_lists.iter()
        .enumerate()
        .flat_map(|(i, vec)| {
            let w = widths[i];
             (0..w)
                .rev()
                .map(|shift| {
                    let idx = w - shift - 1;
                    let mut pushed = 0;
                    vec.iter()
                        .rev()
                        .fold(0, |mut acc, s| {
                            if let Some(ch) = s.chars().nth(idx) {
                                acc += match ch {
                                    ' ' => 0,
                                    _ => {
                                        let digit = ch.to_digit(10).unwrap() as u64 * 10u64.pow(pushed);
                                        pushed += 1;
                                        digit
                                    }
                                };
                            }
                            acc
                        })
                })
                .reduce(|acc, curr| {
                    fns[i](acc, curr)
                })
        }).sum();
    PuzzleResult::U64(sum)
}

type CalcFn = fn(u64, u64) -> u64;
fn parse_fns(string: &str) -> (Vec<CalcFn>, Vec<usize>) {
    let fn_line = string.lines()
        .rev()
        .take(1)
        .next()
        .unwrap();
    let max_line_len = string.lines().map(|l| l.len()).max().unwrap();

    let mut prev = 0;
    let mut widths = Vec::new();
    let fns = fn_line.chars()
        .enumerate()
        .filter(|(_, c)| !c.is_whitespace())
        .map(|(i, c)| {
            if i != prev {
                widths.push(i - prev - 1);
                prev = i;
            }
            match c {
                '*' => |x: u64, y: u64| x * y,
                _ => |x: u64, y: u64| x + y,
            }
        }).collect::<Vec<_>>();
    widths.push(max_line_len - prev);
    (fns, widths)
}

const EXAMPLE: &str = "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  \n";

crate::aoc! {
    part1 { EXAMPLE => 4277556 }
}
