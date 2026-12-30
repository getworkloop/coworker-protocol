# Check the addressed task against a standalone execution engine

Load this checkout's CWR and publication explicitly after the older
built-in modules. The memo checks denial, state identity and delivery
during the mutations. Verify both reader views and the project version.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/areas/cwp/pack-composition.rbel.md")
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwp/memos/task-entity.rbel.md")
(unless (and (= (planning/result 'empty-count) 0)
             (= (planning/result 'counts) '((ok 3 ((remaining-count 1))) (ok 4 ((remaining-count 0)))))
             (= (planning/result 'project-version) 2)
             (= (planning/result 'count-views) '(1 0 ((name "Release")))))
  (error 'unexpected-remaining-count))
'verified-task
```
