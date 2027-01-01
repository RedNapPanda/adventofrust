# Advent of Rust

Advent of Code solutions. Solutions are discovered automatically: drop a file in
`src/aocYY/dayDD.rs` with `part1`/`part2` and an `aoc!` block, and the runner and
tests pick it up.

```sh
cargo run --release                     # every solution that has an input
cargo run --release -- -y 2024 -d 5     # one day (-y accepts 2024 or 24)
cargo run --release -- -y 2025 -p 2     # part 2 of every 2025 day
cargo run -- list                       # discovered solutions
cargo run -- fetch -y 2026 -d 1         # download a day and create its source file
cargo run -- fetch --all                # fill in whatever is missing for every solved day
cargo run -- migrate                    # move old data/ inputs into input/
cargo test                              # example tests
cargo test aoc24::day05                 # one day's example tests
```

## A day

```rust
use crate::PuzzleResult;

pub fn part1(input: &str) -> PuzzleResult { /* ... */ }
pub fn part2(input: &str) -> PuzzleResult { /* ... */ }

const EXAMPLE: &str = "\
3   4
4   3
";

crate::aoc! {
    part1 { EXAMPLE => 11 }
    part2 { EXAMPLE => 31, OTHER_EXAMPLE => "abc" }
}
```

`aoc!` registers the day with the runner (the year and day come from the file
path) and turns each `part` block into a test that checks every
`example => answer` pair.

## Downloading puzzles

`fetch` needs your adventofcode.com `session` cookie, from the `AOC_SESSION`
environment variable, a `.aoc-session` file in the repo root, or
`~/.config/aoc/session`. It saves each part's statement as `part1.md` and
`part2.md`, plus the example, your input and your accepted answers, under
`input/YYYY/dayDD/` (gitignored, see [input/README.md](input/README.md)). It
creates `src/aocYY/dayDD.rs` with the example filled in if the file does not
exist yet. In an existing day file, the only thing it ever changes is adding a
`part2 { ... }` example test to the `aoc!` block once the part 2 example answer
is known (using part 2's own example as `EXAMPLE_2` when it has one).

Fetching a day again only contacts the site when a part's statement, the input
or an accepted answer is still missing, so just run it again after solving
part 1 (to get part 2) or part 2 (to save its answer).
