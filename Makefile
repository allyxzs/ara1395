.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1395 demo
serve: build
	./bin/ara1395 serve
grafico: build
	./bin/ara1395 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1395 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara1395 demo > /dev/null
	./bin/ara1395 curate exemplo/acervo.json > /dev/null
clean:
	cargo clean
	rm -f .grafico-check.svg
