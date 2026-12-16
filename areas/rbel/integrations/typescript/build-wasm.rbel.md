# Build the Wasm module for TypeScript

Developers can build the evaluator with a shell, Python and Rust before they
have a native RBel executable. Keep [the generated script](build-wasm.sh)
in the repository so Desktop can run it directly.

The script finds the bootstrap compiler relative to its own location.
Set `RBEL_WASM` to choose where the host loads the module. The default keeps
builds outside the checkout. The embedding flag exposes the evaluator to
JavaScript through the Wasm host interface.

```rbel code=build
(namespace nil)
(set wasm-build/generator (load "~@/config/generate.rbel.md"))

(def wasm-build/outputs ()
  (list (list "areas/rbel/integrations/typescript/build-wasm.sh"
    (append
      "#!/bin/sh" (list \lf)
      "# Generated from build-wasm.rbel.md. Edit that document and regenerate." (list \lf)
      "set -eu" (list \lf)
      "here=$(CDPATH='' cd -- \"$(dirname -- \"$0\")\" && pwd)" (list \lf)
      "output=${RBEL_WASM:-\"$HOME/.cache/rbel/rbel-typescript.wasm\"}" (list \lf)
      "mkdir -p \"$(dirname -- \"$output\")\"" (list \lf)
      "sh \"$here/../../../../coworkers/rbel-bootstrap/build.sh\" \"$output\" --target wasm32-wasip1 --cfg rbel_wasm_embed" (list \lf)))))

(set wasm-build/result
  (config/document "areas/rbel/integrations/typescript/build-wasm.rbel.md"
                   wasm-build/outputs))
```

After editing, run these commands from the repository root and commit both files.

```sh
rbel areas/rbel/integrations/typescript/build-wasm.rbel.md
rbel areas/rbel/integrations/typescript/build-wasm.rbel.md --check
```
