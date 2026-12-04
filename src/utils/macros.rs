/// Registers the `part1` and `part2` functions of the current day with the
/// runner, and generates tests that run them against the example input.
///
/// The year and day come from the module path (`src/aoc24/day05.rs` is
/// 2024 day 5), so the macro needs no arguments of its own:
///
/// ```ignore
/// const EXAMPLE: &str = "\
/// 3   4
/// 4   3
/// ";
///
/// crate::aoc! {
///     part1 { EXAMPLE => 11 }
///     part2 { EXAMPLE => 31, OTHER_EXAMPLE => "abc" }
/// }
/// ```
///
/// Each `part` block becomes one `#[test]` (`aoc24::day05::aoc_examples::part1`)
/// that checks every `input => answer` pair. Leave a block out, or empty, when
/// there is no usable example.
#[macro_export]
macro_rules! aoc {
    ($($part:ident { $($input:expr => $expected:expr),* $(,)? })*) => {
        ::inventory::submit! {
            $crate::runner::Solution::new(module_path!(), part1, part2)
        }

        #[cfg(test)]
        #[allow(unused_imports)]
        mod aoc_examples {
            use super::*;
            $(
                #[test]
                fn $part() {
                    $(
                        $crate::runner::check_example(module_path!(), stringify!($part), super::$part, $input, $expected);
                    )*
                }
            )*
        }
    };
}
