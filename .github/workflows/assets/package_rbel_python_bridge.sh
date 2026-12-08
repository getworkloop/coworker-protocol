#!/usr/bin/env bash
set -euo pipefail
cd dist
cat > README.md <<'EOF'
# RBel Python bridge preview

This optimized WASI embedding module exports `rbel_alloc`, `rbel_free`,
`rbel_eval`, and `rbel_eval_documents` and imports the named host capability
callback. The bundled Python host uses Wasmtime. It supports complete responses.

Verify the downloaded ZIP or individual Wasm module before use:

```sh
gh attestation verify rbel-python-bridge.wasm --repo getworkloop/coworker-protocol
```

Run the bundled benchmark after extraction:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python benchmark_python_bridge.py
```

The benchmark loads the same 8,187-byte UTF-8 fixture as native PR #118. It
reports Wasmtime compile and instantiation separately from five full text round
trips on a reused Wasmtime instance. Each round trip creates an evaluator,
parses the Bel string, and returns JSON. The native benchmark instead calls a
prepared receiver on an initialized evaluator. No provider calls are made.
`python-bridge.tsv` contains a sample from the release runner.
EOF
printf '\nGitHub source commit: `%s`\n\nCI run: https://github.com/%s/actions/runs/%s\n' \
  "$GITHUB_SHA" "$GITHUB_REPOSITORY" "$GITHUB_RUN_ID" >> README.md
files=(
  rbel-python-bridge.wasm rbel_host.py requirements.txt host-text-review.md
  benchmark_python_bridge.py python-bridge.tsv embedding-tests.log
  toolchain.txt README.md
)
sha256sum "${files[@]}" > SHA256SUMS
zip -q -X "$RELEASE_TAG.zip" "${files[@]}" SHA256SUMS
