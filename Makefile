.PHONY: check fmt lint test

check:
	cargo fmt
	cargo clippy --all-targets
	cargo test

fmt:
	cargo fmt

lint:
	cargo clippy --all-targets

test:
	cargo test
