.PHONY: test plan lint
test lint:
	python3 scripts/check.py
plan:
	python3 scripts/check.py --write
