# Project and task view checks

Run the [view examples](task-views.rbel.md) together so both subscriptions
observe the same sequence of writes.

```rbel example=task-views
(bel/load "task-views.rbel.md")
=> nil
```

## Change the local row

Replace only the shared row in this graph. Both the nested page and
the indexed list should now select the derived predicate. Reverse the
predicates to check that CWP still determines the index order.

```rbel example=compiled-view-composition
(do
  (require "~@/areas/cwp/memos/task-views.rbel.md")
  (with (views task-views/views
         row (record/with (record/get views '~task-row) 'body '((pending? badge)))
         work (record/get views '~assigned-work)
         local (record/with views '~task-row row '~assigned-work
                 (record/with work 'where (reverse (record/get work 'where))))
         (query filters) (i2/compile--view planning/publication 'planning local '~assigned-work)
         page (first (i2/compile--view planning/publication 'planning local '~project-page))
         link (get 'backlog (rest (third page))))
    (list (second query) filters (rest (third query))
          (= (third query) (first (drop link 4)))
          (= (third link) (cwp/revision-ref
                           (cwp/published-relationship planning/published-task 'project))))))
=> ((where assignee status) ((assignee actor) (status assigned)) ((pending? boolean)) t t)
```

## Reject bad views before subscription

Check both the offending declaration and the error. A malformed query
must fail even if there are no rows to display.

```rbel example=compiled-view-errors
(do
  (require "~@/areas/cwp/memos/task-views.rbel.md")
  (with (views task-views/views row (record/get views '~task-row)
         work (record/get views '~assigned-work) page (record/get views '~project-page))
    (map (list
           (record/with work 'row '~unknown)
           (record/with work 'row '~assigned-work)
           (record/with work 'row '~project-page)
           (record/with page 'body '((backlog (list (row ~project-page)))))
           (record/with page 'body '((name (list (row ~task-row)))))
           (record/with page 'body '((remaining-count text)))
           (record/with work 'order '((unknown ascending)))
           (record/with row 'body '((unknown text)))
           (record/with row 'body '((assignee badge)))
           (record/with work 'where '((status assigned)))
           (record/with work 'where '((assignee actor) (status missing)))
           (record/with work 'where '((assignee sam) (status actor)))
           (record/with row 'actions '((complete ((invoke (assign))))))
           (record/with row 'actions
             '((assign ((input ((to (picker ~project)))) (invoke (assign (to (input to)))))))))
      (function (view)
        (let name (record/get view 'name)
          (try reason
            (i2/compile--view planning/publication 'planning (record/with views name view) name)
            reason 'unexpected-success))))))
=> (unknown-view cyclic-view wrong-view-row cyclic-view invalid-view-list
    invalid-view-column invalid-view-order
    invalid-view-column invalid-view-link missing-view-index invalid-view-filter
    invalid-view-filter invalid-view-action invalid-view-input)
```
