# ARA 971 — Materiais por IA
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara971 demo

grafico: build
	./bin/ara971 grafico assets/grafico.svg

serve: build
	./bin/ara971 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara971 grafico /tmp/grafico-971.svg
	diff assets/grafico.svg /tmp/grafico-971.svg
	./bin/ara971 demo > /dev/null
	./bin/ara971 triar exemplo/candidatos.json > /dev/null

clean:
	cargo clean
