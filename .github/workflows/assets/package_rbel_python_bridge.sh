#!/usr/bin/env bash
set -euo pipefail
cd dist
cat > README.md <<'EOF'
# RBel Python bridge with direct UTF-8 input

This optimized WASI embedding module supports passing UTF-8 text as data and
reusing an evaluator within a Python host session. The generic host defaults
to fresh evaluators. Enable reuse explicitly for a session:

```python
from rbel_host import RbelHost

host = RbelHost("rbel-python-bridge.wasm", {}, reuse_evaluator=True)
assert host.eval_text("(fn (text) text)", "Hello, Montréal") == "Hello, Montréal"
```

Build provenance is attached to both the ZIP and the standalone Wasm module.
To verify the unpacked module:

```sh
gh attestation verify rbel-python-bridge.wasm --repo getworkloop/coworker-protocol
```

Reproduce the benchmark after extraction:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python benchmark_text_delivery.py
```

The benchmark checks the same 8,187-byte reviewer fixture on each call.
It measures expression versus direct UTF-8 input, each with a fresh and a
reused evaluator. The included CI results are single-machine measurements.
The bridge accepts complete text input and complete-response capabilities.
EOF
printf '\nGitHub source commit: `%s`\n\nCI run: https://github.com/%s/actions/runs/%s\n' \
  "$GITHUB_SHA" "$GITHUB_REPOSITORY" "$GITHUB_RUN_ID" >> README.md
files=(
  rbel-python-bridge.wasm rbel_host.py requirements.txt host-text-review.md
  benchmark_text_delivery.py python-bridge.tsv embedding-tests.log reviewer-tests.log
  toolchain.txt README.md
)
sha256sum "${files[@]}" > SHA256SUMS
zip -q -X "$RELEASE_TAG.zip" "${files[@]}" SHA256SUMS
