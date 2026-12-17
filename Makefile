.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1243 demo
serve: build
	./bin/ara1243 serve
grafico: build
	./bin/ara1243 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1243 grafico /tmp/ara1243-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1243-grafico-check.svg
	./bin/ara1243 demo > /dev/null
	./bin/ara1243 automate exemplo/cotacoes.json > /dev/null
clean:
	cargo clean
