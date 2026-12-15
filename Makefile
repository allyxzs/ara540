# ARA 540 — Curador de Notícias
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara540 demo

serve: build
	./bin/ara540 serve

grafico: build
	./bin/ara540 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara540 grafico /tmp/grafico-540.svg
	diff assets/grafico.svg /tmp/grafico-540.svg

clean:
	cargo clean
