.PHONY: check ci fmt lint test

FMT_CMD := cargo fmt
LINT_CMD := cargo clippy --all-targets
TEST_CMD := cargo test

check:
	$(FMT_CMD)
	$(LINT_CMD)
	$(TEST_CMD)

ci:
	$(FMT_CMD) --all -- --check
	$(LINT_CMD) --locked -- -D warnings
	$(TEST_CMD) --locked

fmt:
	$(FMT_CMD)

lint:
	$(LINT_CMD)

test:
	$(TEST_CMD)
