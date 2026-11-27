# Advent of Code

Rust solutions organized by year and day.

## Setup

Install a stable Rust toolchain with [rustup](https://rustup.rs/). The project
also needs the native [Z3](https://github.com/Z3Prover/z3) library and headers;
on macOS with Homebrew:

```sh
brew install z3 pkgconf
cargo build --locked
```

If the build reports that `z3.h` is missing, check that Z3 is installed and
that `pkg-config --modversion z3` finds it.

## Run and test

From the repository root, pass the year and day after `--`:

```sh
cargo run -- 2025 1
cargo test
cargo test _2025::one
```

Each day normally runs both parts using its neighboring `input.txt`. The input
is embedded at compile time with `include_str!`, so editing it triggers a
rebuild on the next Cargo run. Tests in each day's module use example inputs.
The existing 2025 day 12 part 1 example currently fails; to run the rest:

```sh
cargo test -- --skip _2025::twelve::test::part1
```

## Add a year or day

- For a new year, add a year module, such as `src/_2026/mod.rs`, and register
  it in `src/main.rs` and its year dispatch match.
- Add a day directory, such as `src/_2026/one/`, with `mod.rs` and
  `input.txt`. Follow an existing day module's `pub fn run()` pattern.
- Declare the day module and add its `run()` function to the match in the
  year module. Then run it with `cargo run -- 2026 1`.

The shared helpers are in `src/utils.rs`. Grids are indexed as `grid[y][x]`;
neighbor coordinates use `(x, y)`, and `get_neighbors` returns the eight
neighbors column by column, from left to right and top to bottom. Grid helpers
assume nonempty rectangular grids.
