//! Solution registry and runner.
//!
//! Solutions register themselves with the [`aoc!`](crate::aoc) macro, which
//! submits a [`Solution`] to an `inventory` collection. Modules are wired up by
//! `build.rs`, so adding `src/aocYY/dayDD.rs` is all it takes to add a day.

use crate::PuzzleResult;
use std::fmt::{Display, Formatter};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub type PartFn = fn(&str) -> PuzzleResult;

/// Root folder for everything downloaded from adventofcode.com (gitignored).
pub const INPUT_DIR: &str = "input";

pub struct Solution {
    module: &'static str,
    pub part1: PartFn,
    pub part2: PartFn,
}

inventory::collect!(Solution);

impl Solution {
    pub const fn new(module: &'static str, part1: PartFn, part2: PartFn) -> Self {
        Self { module, part1, part2 }
    }

    pub fn id(&self) -> PuzzleId {
        PuzzleId::from_module_path(self.module)
            .unwrap_or_else(|| panic!("solution module `{}` must live in src/aocYY/dayDD.rs", self.module))
    }

    pub fn part(&self, part: u8) -> PartFn {
        if part == 1 { self.part1 } else { self.part2 }
    }
}

/// All registered solutions, sorted by year and day.
pub fn solutions() -> Vec<&'static Solution> {
    let mut all = inventory::iter::<Solution>.into_iter().collect::<Vec<_>>();
    all.sort_by_key(|s| s.id());
    all
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PuzzleId {
    pub year: u16,
    pub day: u8,
}

impl PuzzleId {
    pub fn new(year: u16, day: u8) -> Self {
        Self { year, day }
    }

    /// Parses `crate::aoc24::day05` (or any path containing those segments).
    pub fn from_module_path(path: &str) -> Option<Self> {
        let mut year = None;
        let mut day = None;
        for segment in path.split("::") {
            if let Some(y) = segment.strip_prefix("aoc").and_then(|y| y.parse::<u16>().ok()) {
                year = Some(2000 + y);
            } else if let Some(d) = segment.strip_prefix("day").and_then(|d| d.parse::<u8>().ok()) {
                day = Some(d);
            }
        }
        Some(Self::new(year?, day?))
    }

    /// `input/2024/day05`
    pub fn dir(&self) -> PathBuf {
        PathBuf::from(INPUT_DIR).join(self.year.to_string()).join(format!("day{:02}", self.day))
    }

    pub fn input_path(&self) -> PathBuf {
        self.dir().join("input.txt")
    }

    /// `input/2024/day05/part1.md`
    pub fn part_path(&self, part: u8) -> PathBuf {
        self.dir().join(format!("part{part}.md"))
    }

    pub fn answers_path(&self) -> PathBuf {
        self.dir().join("answers.txt")
    }

    /// `src/aoc24/day05.rs`
    pub fn source_path(&self) -> PathBuf {
        PathBuf::from("src")
            .join(format!("aoc{:02}", self.year % 100))
            .join(format!("day{:02}.rs", self.day))
    }
}

impl Display for PuzzleId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} day {:02}", self.year, self.day)
    }
}

/// Reads a puzzle file, normalising Windows line endings so parsers only see `\n`.
pub fn read_input(path: &PathBuf) -> std::io::Result<String> {
    Ok(fs::read_to_string(path)?.replace("\r\n", "\n"))
}

/// Known answers saved by the downloader, one per line (part 1, part 2).
fn known_answers(id: &PuzzleId) -> Vec<String> {
    fs::read_to_string(id.answers_path())
        .map(|s| s.lines().map(|l| l.trim().to_string()).collect())
        .unwrap_or_default()
}

pub struct Filter {
    pub year: Option<u16>,
    pub day: Option<u8>,
    pub part: Option<u8>,
}

pub fn run(filter: &Filter) {
    let selected = solutions()
        .into_iter()
        .filter(|s| filter.year.is_none_or(|y| s.id().year == y))
        .filter(|s| filter.day.is_none_or(|d| s.id().day == d))
        .collect::<Vec<_>>();

    if selected.is_empty() {
        let what = match (filter.year, filter.day) {
            (Some(y), Some(d)) => format!("{}", PuzzleId::new(y, d)),
            (Some(y), None) => format!("{y}"),
            (None, Some(d)) => format!("day {d:02}"),
            (None, None) => "anything".to_string(),
        };
        println!("No solutions found for {what}.");
        if let (Some(y), Some(d)) = (filter.year, filter.day) {
            println!("Run `cargo run -- fetch -y {y} -d {d}` to download it and create {}.", PuzzleId::new(y, d).source_path().display());
        }
        return;
    }

    let parts: Vec<u8> = filter.part.map_or(vec![1, 2], |p| vec![p]);
    let mut executed = 0;
    let mut total = Duration::default();
    let mut year_total: Option<(u16, Duration)> = None;

    for solution in selected {
        let id = solution.id();
        if let Some((year, sum)) = year_total.filter(|(y, _)| *y != id.year) {
            println!("=> Year: {year} | Took: {sum:?}\n");
            year_total = None;
        }
        let input = match read_input(&id.input_path()) {
            Ok(input) => input,
            Err(_) => {
                println!("{id}: no input at {} (run `cargo run -- fetch -y {} -d {}`)", id.input_path().display(), id.year, id.day);
                continue;
            }
        };
        let answers = known_answers(&id);
        let mut day_total = Duration::default();
        for &part in &parts {
            let timer = Instant::now();
            let result = solution.part(part)(&input);
            let elapsed = timer.elapsed();
            let check = match answers.get(part as usize - 1) {
                Some(known) if *known == result.to_string() => " ✓",
                Some(_) => " ✗ (differs from accepted answer)",
                None => "",
            };
            println!("{id} | Part: {part} | Solution: {result}{check} | Took: {elapsed:?}");
            day_total += elapsed;
            executed += 1;
        }
        println!("=> {id} | Took: {day_total:?}");
        total += day_total;
        let (_, sum) = year_total.get_or_insert((id.year, Duration::default()));
        *sum += day_total;
    }
    if let Some((year, sum)) = year_total {
        println!("=> Year: {year} | Took: {sum:?}\n");
    }
    println!("Running a total of {executed} puzzles took {total:?}");
}

/// Used by the tests the [`aoc!`](crate::aoc) macro generates.
pub fn check_example(module: &str, part: &str, solve: PartFn, input: &str, expected: impl Display) {
    let result = solve(input);
    let expected = expected.to_string();
    assert!(result != PuzzleResult::None, "{module}::{part} returned no result for the example");
    assert_eq!(result.to_string(), expected, "{module}::{part} gave the wrong answer for the example");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_module_paths() {
        assert_eq!(PuzzleId::from_module_path("adventofrust::aoc24::day05"), Some(PuzzleId::new(2024, 5)));
        assert_eq!(PuzzleId::from_module_path("adventofrust::aoc26::day12::aoc_examples"), Some(PuzzleId::new(2026, 12)));
        assert_eq!(PuzzleId::from_module_path("adventofrust::utils"), None);
    }

    #[test]
    fn every_solution_has_a_unique_id() {
        let ids = solutions().iter().map(|s| s.id()).collect::<Vec<_>>();
        let mut deduped = ids.clone();
        deduped.dedup();
        assert_eq!(ids, deduped);
        assert!(!ids.is_empty());
    }

    #[test]
    fn paths() {
        let id = PuzzleId::new(2026, 3);
        assert_eq!(id.input_path(), PathBuf::from("input/2026/day03/input.txt"));
        assert_eq!(id.source_path(), PathBuf::from("src/aoc26/day03.rs"));
    }
}
