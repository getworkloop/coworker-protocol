# Root view contracts

Compile both views from source. The shipped plans must match i2 exactly.
An unknown capability or a tighter ceiling on either query must
prevent the full view from compiling. Compact stays independent.

```rbel example=root-views
(require "views.rbel.md")
=> nil

(do
  (set registry workloop/registry
       views workloop-views/views
       queries (record/get registry 'queries)
       query (record/get queries '~workloop/conversation-history)
       fields (record/get query 'select)
       less (record/with fields 'messages (record/without (record/get fields 'messages) 'author))
       narrow (record/with registry 'queries
                (record/with queries '~workloop/conversation-history (record/with query 'select less)))
       profile (record/get queries '~workloop/profile-query)
       private (record/with registry 'queries
                 (record/with queries '~workloop/profile-query
                   (record/with profile 'select '((profile ((name t)))))))
       detail (record/get views 'detail)
       only (record/with views 'detail
              (record/with detail 'body (record/without (record/get detail 'body) 'text)))
       simple (i2/compile--root workloop/publication 'workloop registry only 'full)
       unknown (record/with views 'author (record/with (record/get views 'author) 'capability '~missing))
       missing (record/with views 'full (record/with (record/get views 'full) 'capability '~missing)))
  (define-function attempt (source roots)
    (try reason (i2/compile--root workloop/publication 'workloop source roots 'full)
      reason 'unexpected))
  (list (map '(compact full) (function (key)
          (= (record/get workloop-views/plans key) (workloop/view key))))
        (map (rest (first (drop (get 'messages (rest (third (second simple)))) 4))) first)
        (attempt registry missing)
        (attempt narrow views)
        (attempt registry unknown)
        (attempt private views)
        (= (workloop/view 'compact)
           (i2/compile--root workloop/publication 'workloop private unknown 'compact))))
=> ((t t) (author) outside-query outside-query outside-query outside-query t)
```
