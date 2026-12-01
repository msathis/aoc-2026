# Advent of Code 2026 (Rust)

## Layout

```
src/
  main.rs         CLI entry point: parses args, dispatches to day modules, times runs
  lib.rs          Crate root (pub mod days; pub mod utils;)
  utils.rs        read_input / read_example helpers
  days/
    mod.rs        Declares each day module
    day01.rs      Template day (copy for new days)
inputs/
  dayNN.txt       Your puzzle input (git-ignored, per AoC rules)
  examples/       Example inputs from puzzle descriptions (tracked)
scripts/
  new_day.sh      Scaffolds a new day from the day01 template
```

Each day module exposes:

```rust
pub fn part1(input: &str) -> String;
pub fn part2(input: &str) -> String;
```

## Usage

```sh
cargo run --release -- 1      # run both parts of day 1
cargo run --release -- 1 2    # run only part 2 of day 1
cargo test                    # run tests (example tests are #[ignore] until filled in)
cargo test -- --ignored       # run the ignored example tests
```

Puzzle input is read from `inputs/dayNN.txt` (zero-padded, e.g. `inputs/day01.txt`).

## Adding a new day

Either use the generator:

```sh
scripts/new_day.sh 2
```

or do it by hand:

1. Create `src/days/dayNN.rs` with `part1` and `part2` (copy `day01.rs`).
2. Add `pub mod dayNN;` to `src/days/mod.rs`.
3. Add a match arm in `solvers()` in `src/main.rs`, e.g. `2 => Some((day02::part1, day02::part2)),`.
4. Add the puzzle input to `inputs/dayNN.txt` and the example to `inputs/examples/dayNN.txt`.
5. Fill in the example test expectations and remove `#[ignore]`.
