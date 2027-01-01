RUFF ?= ruff
IX ?= ix

.PHONY: generate index lint check test verify smoke m73

generate:
	python3 scripts/catalog.py

index:
	$(IX) marketplace index catalog.json --output-dir . --from-source-list

lint:
	$(RUFF) check scripts tests
	$(RUFF) format --check scripts tests

check:
	python3 scripts/catalog.py --check
	git diff --check
	claude plugin validate .

test:
	python3 -m unittest discover -s tests -v

verify: lint check test
	python3 scripts/catalog.py --check --remote

smoke:
	python3 scripts/smoke.py

m73:
	cargo run --locked --bin m73 -- $(M73_COMMAND)
