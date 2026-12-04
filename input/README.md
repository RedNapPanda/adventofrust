# Puzzle files

Everything in this folder except this README is gitignored: Advent of Code asks
that puzzle text and inputs are not shared.

```
input/
  2024/
    day05/
      input.txt     your puzzle input (read by the runner)
      puzzle.md     the problem statement
      example.txt   the first example block of the statement
      answers.txt   your accepted answers, one per line; the runner marks results ✓ / ✗
```

`cargo run -- fetch -y 2024 -d 5` fills a day in. It needs your adventofcode.com
`session` cookie in `AOC_SESSION`, `.aoc-session` (repo root) or
`~/.config/aoc/session`.

Moving from the old layout: `data/aoc24/day05` becomes `input/2024/day05/input.txt`.
