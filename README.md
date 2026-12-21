# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.

> I'm using this year's puzzles to learn Rust, so some of the code here is probably
> not the most idiomatic or efficient way to do things. If you spot something that
> could be done better, feel free to open an issue — I'd love to learn from it.

## Progress

All 12 days solved. Each one lives in its own binary under [`src/bin/`](src/bin), with tests built from the puzzle's examples.

## Running

Puzzle inputs aren't included in the repo (Advent of Code asks people not to share them).
Put your own input at `inputs/dayXX.txt`, then:

```sh
make run DAY=day05     # run a day's solution
make test DAY=day05    # run its tests
make check DAY=day05   # fmt + clippy + tests
```

Or with plain Cargo: `cargo run --bin day05`.

## Built with

- Rust (edition 2024), standard library only — no external crates.
