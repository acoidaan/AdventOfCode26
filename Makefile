DAY ?= day01

.PHONY: run test check solve

run:
	cargo run --quiet --bin $(DAY)

test:
	cargo test --bin $(DAY)

check:
	cargo fmt --check
	cargo clippy --bin $(DAY) -- -D warnings
	cargo test --bin $(DAY)

solve: check run
