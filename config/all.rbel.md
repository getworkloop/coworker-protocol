# Generate repository configuration

Load the definitions first, then validate and stage all files together.
Run `rbel config/all.rbel.md --check` for a read-only comparison.

```rbel code=all
(namespace nil)
(set config/collect t)
(set config/ci (require "ci.rbel.md"))
(set config/worker (require "wrangler.rbel.md"))
(set config/site (require "~@/site/site.rbel.md"))
(set config/wasm-build (require "~@/areas/rbel/integrations/typescript/build-wasm.rbel.md"))
(set config/collect nil)

(define-function config/outputs ()
  (append (ci/outputs) (wrangler/outputs) (site/outputs) (wasm-build/outputs)))

(set config/result (config/run "config/all.rbel.md" config/outputs "cwr config generate"))
```
