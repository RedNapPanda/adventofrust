# Puzzle files

Everything in this folder except this README is gitignored: Advent of Code asks
that puzzle text and inputs are not shared.

```
input/
  2024/
    day05/
      part1.md      part 1 of the problem statement
      part2.md      part 2 (appears once part 1 is solved and fetched again)
      input.txt     your puzzle input (read by the runner)
      example.txt   the first example block of the statement
      answers.txt   your accepted answers, one per line; the runner marks results ✓ / ✗
```

- `cargo run -- fetch -y 2024 -d 5` fills in one day.
- `cargo run -- fetch -y 2024` or `cargo run -- fetch --all` does the same for
  every day that already has a solution.
- A day that already has both parts, an input and all its accepted answers is
  skipped without contacting the site. After solving a part, just run `fetch`
  again to get part 2 and save the new answer. `--force` downloads everything
  again.

Fetching needs your adventofcode.com `session` cookie in `AOC_SESSION`,
`.aoc-session` (repo root) or `~/.config/aoc/session`.

Run `cargo run -- migrate` once to bring older files into this layout: it moves
`data/aocYY/dayDD` to `input/YYYY/dayDD/input.txt` and splits an older
`puzzle.md` into `part1.md` and `part2.md`. It never overwrites a file that is
already in the new place.
