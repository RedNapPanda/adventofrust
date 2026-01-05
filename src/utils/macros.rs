#[macro_export]
macro_rules! puzzle_year_days {
    ($year:literal $(,$day:literal)*) => {
        paste! {
            mod [<aoc $year>];
            fn [<puzzle_year_ $year>](day: &PuzzleDay, part: &PuzzlePart) -> Option<fn(&str) -> PuzzleResult> {
                    #[allow(unreachable_patterns)]
                    match day {
                    $(
                     PuzzleDay::[<D $day>] => match part {
                        PuzzlePart::P1 => Some([<aoc $year>]::[<day $day>]::part1),
                        PuzzlePart::P2 => Some([<aoc $year>]::[<day $day>]::part2),
                    }
                    )*,
                    _ => None
                }
            }
        }
    }
}

#[macro_export]
macro_rules! puzzle_year_fn {
    ($($year:literal),*) => {
        paste! {
            fn puzzle_year_fn(year: &PuzzleYear, day: &PuzzleDay, part: &PuzzlePart) -> Option<impl Fn(&str) -> PuzzleResult> {
                match year {
                    $(
                    PuzzleYear::[<Y $year>] => [<puzzle_year_ $year>](day, part),
                    )*
                    _ => None
                }
            }
        }
    }
}