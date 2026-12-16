# ARA 213 — Moderação Justa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara213 demo

serve: build
	./bin/ara213 serve

grafico: build
	./bin/ara213 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara213 grafico /tmp/ara213-grafico-check.svg
	diff assets/grafico.svg /tmp/ara213-grafico-check.svg
	./bin/ara213 demo > /dev/null
	./bin/ara213 triar exemplo/casos.json > /dev/null

clean:
	cargo clean
