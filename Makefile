.PHONY: build test fmt lint clean

build:
	cargo build --release

test:
	cargo test

fmt:
	cargo fmt --all

lint:
	cargo clippy -- -D warnings

clean:
	cargo clean

check: fmt lint test
