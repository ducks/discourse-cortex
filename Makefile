.PHONY: test plan lint check-plan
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

.PHONY: demo-verify
demo-verify:
	scripts/demo.sh verify

.PHONY: test-viewer
test-viewer:
	cargo build --locked
	npm --prefix web run build
	node scripts/test-viewer.cjs

.PHONY: live-refresh
live-refresh:
	cargo build --locked
	npm --prefix web run build
	node scripts/test-refresh.cjs
