.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara266 demo

grafico: build
	./bin/ara266 grafico assets/grafico.svg

serve: build
	./bin/ara266 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara266 grafico /tmp/ara266-grafico-check.svg
	diff assets/grafico.svg /tmp/ara266-grafico-check.svg
	./bin/ara266 demo > /dev/null
	./bin/ara266 planejar exemplo/horta.json > /dev/null

clean:
	cargo clean
