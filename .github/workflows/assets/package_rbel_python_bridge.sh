#!/usr/bin/env bash
set -euo pipefail
cd dist
cat > README.md <<'EOF'
# Optimized RBel Python/Wasm bridge

The bridge accepts UTF-8 text as data and complete-response host capabilities.
The Python host uses fresh evaluators by default. Enable evaluator reuse for
each session that shares a loaded program.

```python
from rbel_host import RbelHost

host = RbelHost("rbel-python-bridge.wasm", {}, reuse_evaluator=True)
assert host.eval_text("(fn (text) text)", "Hello, Montréal") == "Hello, Montréal"
```

GitHub Actions attested the release ZIP and standalone Wasm module. Verify an
asset with the GitHub CLI before using it.

```sh
gh attestation verify rbel-python-bridge.wasm --repo getworkloop/coworker-protocol --deny-self-hosted-runners
```

The package includes CI results for the UTF-8 delivery benchmark and the
unchanged ordered source matcher. Run either from the extracted bundle.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python benchmark_text_delivery.py
.venv/bin/python projects/writing-graders/benchmark_source_match.py rbel-python-bridge.wasm --gaps 100 1000 8000
```
EOF
printf '\nRuntime source commit: `%s`\n\nWorkflow commit: `%s`\n\nCI run: https://github.com/%s/actions/runs/%s\n' \
  "$RELEASE_SOURCE" "$GITHUB_SHA" "$GITHUB_REPOSITORY" "$GITHUB_RUN_ID" >> README.md
files=(
  rbel-python-bridge.wasm rbel_host.py requirements.txt host-text-review.md
  benchmark_text_delivery.py python-bridge.tsv source-match.tsv
  areas/rbel/python-integration/rbel_host.py areas/rbel/benchmark-source-match.rbel.md
  projects/writing-graders/benchmark_source_match.py
  embedding-tests.log reviewer-tests.log toolchain.txt README.md
)
sha256sum "${files[@]}" > SHA256SUMS
zip -q -X "$RELEASE_TAG.zip" "${files[@]}" SHA256SUMS
