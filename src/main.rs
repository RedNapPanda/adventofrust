#![allow(clippy::zero_prefixed_literal)]

use color_eyre::eyre::Result;
use itertools::Itertools;
use paste::paste;
use std::fmt::{Display, Formatter};
use std::fs;
use std::ops::Add;
use std::str::FromStr;
use std::time::{Duration, Instant};
use structopt::StructOpt;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

mod utils;

puzzle_year_fn!(15, 19, 24, 25);
puzzle_year_days!(15, 01);
puzzle_year_days!(19, 01, 02, 03, 04, 05);
puzzle_year_days!(24, 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25);
puzzle_year_days!(25, 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11, 12);

fn main() -> Result<()> {
    color_eyre::install()?;
    let opt = Opt::from_args();
    let years = opt.year.map_or(PuzzleYear::iter().collect_vec(), |year| vec![year]);
    let days = opt.day.map_or(PuzzleDay::iter().collect_vec(), |day| vec![day]);
    let parts = opt.part.map_or(PuzzlePart::iter().collect_vec(), |part| vec![part]);
    let mut results = vec![vec![vec![None; parts.len()]; days.len()]; years.len()];

    for (year_n, year) in years.iter().enumerate() {
        for (day_n, day) in days.iter().enumerate() {
            for (part_n, part) in parts.iter().enumerate() {
                if let Some(puzzle_fn) = puzzle_year_fn(year, day, part) {
                    let puzzle_input = fs::read_to_string(format!("data/aoc{}/day{}", year, day))?;
                    let timer = Instant::now();
                    let result = puzzle_fn(&puzzle_input);
                    let elapsed = timer.elapsed();
                    results[year_n][day_n][part_n] = Some((result, elapsed));
                }
            }
        }
    }
    let mut executed = 0;
    let mut total_sum = Duration::default();
    for (year, year_results) in results.iter().enumerate() {
        let mut year_sum: Option<Duration> = None;
        for (day, day_results) in year_results.iter().enumerate() {
            let mut day_sum: Option<Duration> = None;
            for (part, part_opt) in day_results.iter().enumerate() {
                if let Some((puzzle_result, duration)) = part_opt {
                    println!("Part: {} | Solution: {} | Took: {:?}", parts[part], puzzle_result, duration);
                    day_sum = day_sum.map(|s| s.add(*duration)).or(Some(*duration));
                    executed += 1;
                }
            }
            if let Some(sum) = day_sum {
                println!("=> Day: {} | Took: {:?}", days[day], sum);
                year_sum = year_sum.map(|s| s.add(sum)).or(Some(sum));
            }
        }
        if let Some(sum) = year_sum {
            println!("=> Year: {} | Took: {:?}", years[year], sum);
            total_sum = total_sum.add(sum);
        }
    }
    println!("Running a total of {} puzzles took {:?}", executed, total_sum);
    Ok(())
}

#[derive(Debug, StructOpt)]
#[structopt(name = "aoc")]
struct Opt {
    #[structopt(short, long)]
    year: Option<PuzzleYear>,
    #[structopt(short, long)]
    day: Option<PuzzleDay>,
    #[structopt(short, long)]
    part: Option<PuzzlePart>,
}

#[derive(Debug, Eq, PartialEq, Clone, Default)]
enum PuzzleResult {
    I32(i32),
    I64(i64),
    ISize(isize),
    U32(u32),
    U64(u64),
    USize(usize),
    String(String),
    #[default] None,
}

impl Display for PuzzleResult {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PuzzleResult::I32(v) => write!(f, "{}", v),
            PuzzleResult::I64(v) => write!(f, "{}", v),
            PuzzleResult::ISize(v) => write!(f, "{}", v),
            PuzzleResult::U32(v) => write!(f, "{}", v),
            PuzzleResult::U64(v) => write!(f, "{}", v),
            PuzzleResult::USize(v) => write!(f, "{}", v),
            PuzzleResult::String(v) => write!(f, "{}", v),
            _ => write!(f, "None"),
        }
    }
}

#[derive(Debug, EnumIter)]
enum PuzzleYear {
    Y15,
    Y16,
    Y17,
    Y18,
    Y19,
    Y20,
    Y21,
    Y22,
    Y23,
    Y24,
    Y25,
}

impl Display for PuzzleYear {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let v = match self {
            PuzzleYear::Y15 => "15",
            PuzzleYear::Y16 => "16",
            PuzzleYear::Y17 => "17",
            PuzzleYear::Y18 => "18",
            PuzzleYear::Y19 => "19",
            PuzzleYear::Y20 => "20",
            PuzzleYear::Y21 => "21",
            PuzzleYear::Y22 => "22",
            PuzzleYear::Y23 => "23",
            PuzzleYear::Y24 => "24",
            PuzzleYear::Y25 => "25",
        };
        write!(f, "{}", v)
    }
}

impl FromStr for PuzzleYear {
    type Err = &'static str;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "15" => Ok(PuzzleYear::Y15),
            "16" => Ok(PuzzleYear::Y16),
            "17" => Ok(PuzzleYear::Y17),
            "18" => Ok(PuzzleYear::Y18),
            "19" => Ok(PuzzleYear::Y19),
            "20" => Ok(PuzzleYear::Y20),
            "21" => Ok(PuzzleYear::Y21),
            "22" => Ok(PuzzleYear::Y22),
            "23" => Ok(PuzzleYear::Y23),
            "24" => Ok(PuzzleYear::Y24),
            "25" => Ok(PuzzleYear::Y25),
            _ => Err("Invalid puzzle year"),
        }
    }
}

#[derive(Debug, EnumIter)]
enum PuzzleDay {
    D01,
    D02,
    D03,
    D04,
    D05,
    D06,
    D07,
    D08,
    D09,
    D10,
    D11,
    D12,
    D13,
    D14,
    D15,
    D16,
    D17,
    D18,
    D19,
    D20,
    D21,
    D22,
    D23,
    D24,
    D25,
}

impl Display for PuzzleDay {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let v = match self {
            PuzzleDay::D01 => "01",
            PuzzleDay::D02 => "02",
            PuzzleDay::D03 => "03",
            PuzzleDay::D04 => "04",
            PuzzleDay::D05 => "05",
            PuzzleDay::D06 => "06",
            PuzzleDay::D07 => "07",
            PuzzleDay::D08 => "08",
            PuzzleDay::D09 => "09",
            PuzzleDay::D10 => "10",
            PuzzleDay::D11 => "11",
            PuzzleDay::D12 => "12",
            PuzzleDay::D13 => "13",
            PuzzleDay::D14 => "14",
            PuzzleDay::D15 => "15",
            PuzzleDay::D16 => "16",
            PuzzleDay::D17 => "17",
            PuzzleDay::D18 => "18",
            PuzzleDay::D19 => "19",
            PuzzleDay::D20 => "20",
            PuzzleDay::D21 => "21",
            PuzzleDay::D22 => "22",
            PuzzleDay::D23 => "23",
            PuzzleDay::D24 => "24",
            PuzzleDay::D25 => "25",
        };
        write!(f, "{}", v)
    }
}

impl FromStr for PuzzleDay {
    type Err = &'static str;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "1" => Ok(PuzzleDay::D01),
            "2" => Ok(PuzzleDay::D02),
            "3" => Ok(PuzzleDay::D03),
            "4" => Ok(PuzzleDay::D04),
            "5" => Ok(PuzzleDay::D05),
            "6" => Ok(PuzzleDay::D06),
            "7" => Ok(PuzzleDay::D07),
            "8" => Ok(PuzzleDay::D08),
            "9" => Ok(PuzzleDay::D09),
            "10" => Ok(PuzzleDay::D10),
            "11" => Ok(PuzzleDay::D11),
            "12" => Ok(PuzzleDay::D12),
            "13" => Ok(PuzzleDay::D13),
            "14" => Ok(PuzzleDay::D14),
            "15" => Ok(PuzzleDay::D15),
            "16" => Ok(PuzzleDay::D16),
            "17" => Ok(PuzzleDay::D17),
            "18" => Ok(PuzzleDay::D18),
            "19" => Ok(PuzzleDay::D19),
            "20" => Ok(PuzzleDay::D20),
            "21" => Ok(PuzzleDay::D21),
            "22" => Ok(PuzzleDay::D22),
            "23" => Ok(PuzzleDay::D23),
            "24" => Ok(PuzzleDay::D24),
            "25" => Ok(PuzzleDay::D25),
            _ => Err("Invalid puzzle day {}"),
        }
    }
}

#[derive(Debug, EnumIter)]
enum PuzzlePart {
    P1,
    P2,
}

impl Display for PuzzlePart {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let v = match self {
            PuzzlePart::P1 => "1",
            PuzzlePart::P2 => "2",
        };
        write!(f, "{}", v)
    }
}

impl FromStr for PuzzlePart {
    type Err = &'static str;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "1" => Ok(PuzzlePart::P1),
            "2" => Ok(PuzzlePart::P2),
            _ => Err("Invalid puzzle part"),
        }
    }
}