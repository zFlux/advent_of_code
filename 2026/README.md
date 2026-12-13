# Advent of Code 2026 (Rust)

```sh
scripts/fetch                         # download every unlocked day's input, puzzle text and example
scripts/fetch 3                       # download day 3's puzzle text again (after solving part 1, for part 2)
cargo run --release -- 3              # run day 3 on the real input
cargo run --release -- 3 -s -p 1      # day 3, part 1 only, on the example input
cargo run --release -- all            # run every day
cargo test                            # check the answers saved in each day's tests
```

- `src/days/dayNN.rs`: `parse`, `part_one`, `part_two`, plus tests holding the expected answers.
  Set `PART_ONE_SAMPLE` and the other constants as you solve; a test whose constant is `None` is skipped.
- `src/util/`: `Grid`, `Point` and `ints()`, helpers that come up across days.
- `inputs/` and `puzzles/` are gitignored. Puzzle text and inputs belong to Advent of Code.
- If a part-two example differs from part one's, save it as `inputs/dayNN.sample2.txt`.

## Session cookie

`scripts/fetch` needs your adventofcode.com `session` cookie, read from `~/.config/aoc/session`
or the `AOC_SESSION` environment variable. Run `scripts/fetch --check` to test it; if it has
expired, the script prints how to get a new one. Optionally set `AOC_CONTACT` to add contact info
to the User-Agent header, as the site requests.
