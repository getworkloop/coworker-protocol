# Check the conversation host’s public entry point

Run `../rbel-log/target/debug/rbel-log :memory: test_project.rbel.md`
from this directory. The log host needs `project/open`. Loading the
project must keep its graph builder and request handler private.

```rbel code
(require "~cwr")
(require "~@/cwr.rbel.md")
(unless project/open (error 'missing-project-entry))
(when (or (safe project/create--graph) (safe project/handle--request)
          (safe create--graph) (safe handle--request))
  (error 'shared-project-helper))
```
