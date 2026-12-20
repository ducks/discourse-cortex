.PHONY: test plan lint
test: check-plan
	cargo test --locked
lint: check-plan
	cargo fmt --check
	cargo clippy --all-targets --locked -- -D warnings
check-plan:
	python3 scripts/check.py
plan:
	python3 scripts/check.py --write

live-%:
	cargo build --locked
	python3 scripts/live.py $*
