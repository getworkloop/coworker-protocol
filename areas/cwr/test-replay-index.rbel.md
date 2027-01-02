# Rebuild the send index on a graph without a schema

Use the same suffix for two long request IDs. The last three characters
also select the same branch as the short ID in reverse order. A retry
must still resolve the full ID for the right actor after replay.

```rbel example=replay-send-index
(do
  (require "~cwr")
  (require "adapters/graph-log.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (unless (= position (length entries)) (error 'unexpected-position))
         (set entries (append entries (list value)))
         (+ position 1)))
  (define-function fresh ()
    (cwr/initialize--graph
      '((ref demo) (runtime_ref local) (bindings ((dan desktop) (lee desktop)))
        (grants ((post dan (send-message)) (also lee (send-message))))
        (resources (((demo conversation 0) ((message_refs nil)) (dan lee)))))))
  (define-function post (graph actor id text)
    (cwr/send--message (cwr/open--session graph actor) '(demo conversation 0)
      (record/create 'send_id id 'text text) (if (identical? actor 'dan) '(post) '(also))))
  (set graph (graph-log/open (fresh) "test" "one")
       a "01948209-39ff-7a0c-9d18-000000000abc"
       b "01948209-39ff-7a0c-9d18-111111111abc"
       one (post graph 'dan a "first")
       follower (fresh) refresh (graph-log/reader follower "test" "one")
       two (post graph 'dan b "second")
       three (post graph 'lee a "third")
       four (post graph 'dan "cba" "short")
       five (post graph 'dan "cbaX" "four")
       six (post graph 'dan "é日abc" "unicode")
       reopened (graph-log/open (fresh) "test" "one"))
  (list (refresh) (= (cwr/request-tree (cwr/get--graph-state follower))
                     (cwr/request-tree (cwr/get--graph-state reopened)))))
=> (7 t)

(list (= one (post reopened 'dan a "first"))
      (= two (post reopened 'dan b "second"))
      (= three (post reopened 'lee a "third"))
      (= four (post reopened 'dan "cba" "short"))
      (= five (post reopened 'dan "cbaX" "four"))
      (= six (post reopened 'dan "é日abc" "unicode"))
      (try reason (post reopened 'dan b "changed") reason 'unexpected)
      (length entries))
=> (t t t t t t send-id-conflict 7)
```

## Reject invalid rows before publishing the new state

An extra field in an ordinary record still needs pin validation, even
if a more recent plain row is the first row of the incoming history.

```rbel example=replay-plain-prefix
(do
  (require "~cwr")
  (set initial (cwr/get--graph-state (cwr/initialize--graph '((ref demo))))
       plain '((demo message 2) 2 (dan) nil)
       invalid '((demo message 1) 1 (dan) nil bogus))
  (list (try reason (cwr/index--changes 'demo initial (list 2 (list plain invalid) nil))
          reason 'unexpected)
        (try reason (cwr/index--changes 'demo (list 1 (list plain) nil) '(2 nil nil))
          reason 'unexpected)
        (try reason (cwr/index--changes 'demo '(1 nil (old)) '(2 nil nil))
          reason 'unexpected)))
=> (invalid-record-pin missing-record-history missing-request-history)
```
