.PHONY: test plan lint check-plan
test: check-plan
	python3 scripts/test_regression.py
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

.PHONY: eval-meta
eval-meta:
	cargo build --locked --example eval_meta
	python3 scripts/eval_meta.py evidence-private/meta.json

.PHONY: eval-expanded
eval-expanded:
	cargo build --locked --example eval_meta
	python3 scripts/eval_meta.py evidence-private/meta-expanded.json --expanded

.PHONY: investigate
investigate:
	cargo build --locked
	target/debug/cortex meta evidence-private/meta-expanded.json --investigate > evidence-private/investigations.json
	python3 scripts/digest.py evidence-private/investigations.json > evidence-private/digest.html

.PHONY: code-map
code-map:
	cargo build --locked
	mkdir -p evidence-private
	target/debug/cortex code > evidence-private/code-graph.json
	python3 scripts/code_map.py < evidence-private/code-graph.json > evidence-private/code.html

.PHONY: code-demo
code-demo:
	cargo build --locked --bin cortex-code-mcp
	python3 film/code-demo.py

.PHONY: regression-loop
regression-loop:
	cargo build --locked
	python3 scripts/regression.py --record

.PHONY: compare-refresh
compare-refresh:
	cargo build --locked
	python3 scripts/compare_probe.py tests/refresh-plan.json --base 5580864

.PHONY: review-demo
review-demo:
	cargo build --locked
	python3 scripts/compare_probe.py tests/refresh-plan.json --base 5580864 --capture-demo
	python3 scripts/review_demo.py
	node scripts/test-review-demo.cjs

.PHONY: society society-batches society-live society-forum
society-batches:
	cargo build --locked --bin cortex-society
	mkdir -p evidence-private
	target/debug/cortex-society --seed 10000 --runs 1000 > evidence-private/society-replication.json

society: society-batches
	target/debug/cortex-society > evidence-private/society-local.json
	node web/society/build.mjs --local

society-forum: society-batches
	python3 scripts/society.py
	node web/society/build.mjs

society-live: society-batches
	node web/society/build.mjs --live
	python3 scripts/society.py --live

.PHONY: recall-demo
recall-demo: eval-expanded
	python3 scripts/recall_demo.py
	node scripts/test-recall-demo.cjs
