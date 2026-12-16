# Async host Worker

Wrangler reads the checked-in [Worker settings](../experiments/async-host/wrangler.toml)
when starting the local experiment. Keep that file usable without a build step.
Edit the values here and run these commands from the repository root.

```sh
rbel config/wrangler.rbel.md
rbel config/wrangler.rbel.md --check
```

The entry point is relative to the TOML file. Wrangler expects the compatibility
date as a string, so keep the quotes when updating it.

```rbel code=worker
(namespace nil)
(set wrangler/generator (require "generate.rbel.md"))
(set wrangler/worker
  '(object
     ("name" "rbel-async-spike")
     ("main" "worker.mjs")
     ("compatibility_date" "2026-04-01")))
```

The same renderer supplies the bytes for generation and read-only comparison.

```rbel code=output
(define-function wrangler/outputs ()
  (list (list "experiments/async-host/wrangler.toml"
              (std/toml/encode wrangler/worker))))

(set wrangler/result (config/document "config/wrangler.rbel.md" wrangler/outputs))
```
