# Build the Wasm module for TypeScript

Developers can build the evaluator with a shell, Python and Rust before they
have a native RBel executable. Keep [the generated script](build-wasm.sh)
in the repository so Desktop can run it directly.

The script finds the bootstrap compiler relative to its own location.
Set `RBEL_WASM` to choose where the host loads the module. The default keeps
builds outside the checkout. The embedding flag exposes the evaluator to
JavaScript through the Wasm host interface.

```rbel code=load
(namespace nil)
(set wasm-build/generator (require "~@/config/generate.rbel.md"))
```

```rbel string bind=wasm-build/script
#!/bin/sh
# Generated from build-wasm.rbel.md. Edit that document and regenerate.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
output=${RBEL_WASM:-"$HOME/.cache/rbel/rbel-typescript.wasm"}
mkdir -p "$(dirname -- "$output")"
sh "$here/../../../../coworkers/rbel-bootstrap/build.sh" "$output" --target wasm32-wasip1 --cfg rbel_wasm_embed
```

```rbel code=build
(def wasm-build/outputs ()
  (list (list "areas/rbel/integrations/typescript/build-wasm.sh" wasm-build/script)))

(set wasm-build/result
  (config/document "areas/rbel/integrations/typescript/build-wasm.rbel.md"
                   wasm-build/outputs))
```

After editing, run these commands from the repository root and commit both files.

```sh
rbel areas/rbel/integrations/typescript/build-wasm.rbel.md
rbel areas/rbel/integrations/typescript/build-wasm.rbel.md --check
```
