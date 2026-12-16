# ARA 286 — Crises & Solidariedade
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara286 demo

serve: build
	./bin/ara286 serve

grafico: build
	./bin/ara286 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara286 demo > /dev/null
	./bin/ara286 organizar exemplo/crise.json > /dev/null
	./bin/ara286 grafico /tmp/grafico-286.svg
	diff assets/grafico.svg /tmp/grafico-286.svg

clean:
	cargo clean
