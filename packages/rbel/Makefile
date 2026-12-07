.PHONY: bootstrap wasm-tools test native native-test bel-compatibility bench

PYTHON ?= python3
BEL_CHAPTER ?= literate/bel.rbel.md
BEL_CHECK_FLAGS ?= --corpus all --sessions --evaluator
BEL_PUBLISHED_EXAMPLES = $(if $(BEL_EXAMPLES_FILE),--examples-file "$(BEL_EXAMPLES_FILE)",--published-examples)
WASM = implementation/native/wasm

bootstrap: wasm-tools
	$(PYTHON) literate/bootstrap-wasm.py

wasm-tools:
	npm install --prefix target/bel-wasm-tools --no-save --ignore-scripts wabt@1.0.39

test: bootstrap
	$(PYTHON) literate/check_test.py
	target/rbel-wasm-bootstrap/bin/rbel check $(WASM)/../examples/bootstrap/06-control-frontmatter.rbel.md
	$(PYTHON) literate/check.py --bootstrap-chapters
	$(PYTHON) -m unittest discover -s literate -p 'bel_compatibility*_test.py'
	$(PYTHON) $(WASM)/verify-runtime-core.py
	$(PYTHON) literate/verify-bootstrap-command.py
	$(PYTHON) literate/check-compiler-chapters.py
	$(PYTHON) $(WASM)/command/verify-modules.py --portable-only
	$(PYTHON) $(WASM)/command/verify-numbers.py --portable --rbel target/rbel-wasm-bootstrap/bin/rbel

native:
	$(PYTHON) $(WASM)/command/setup-tools.py
	$(PYTHON) $(WASM)/command/build-command.py

native-test: bootstrap
	$(PYTHON) $(WASM)/command/verify-command.py
	$(PYTHON) $(WASM)/command/verify-modules.py
	$(PYTHON) $(WASM)/command/verify-numbers.py

bel-compatibility:
	$(PYTHON) literate/verify-bel-compatibility.py "$(BEL_CHAPTER)" $(BEL_PUBLISHED_EXAMPLES) $(BEL_CHECK_FLAGS)

bench: bootstrap
	node bench/run.mjs
