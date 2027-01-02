# Meter one title read

The active responder can request a registered title reader within its
program grant. Only the host can enable that program or report its
measurement. The RBel sandbox limits apply to one run. A conversation's
[budget](budget.rbel.md) never determines whether this program runs.

## Bind the reader to one build and scope

```rbel code
(namespace title)
(require "~cwr")
(require "~@/directory.rbel.md")
(require "~@/budget.rbel.md")
(set schema
  '((types
     ((title-grant
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc53)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc53@01a2d419-4216-77c0-8b9e-bb290011dc54)))
        (fields ((decision text) (issuer text) (recipient text) (scope integer)
                 (capability text) (build text) (valid_from integer) (expires_at integer)))
        (policy ((read readers)))))
      (title-charge
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc65)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc65@01a2d419-4216-77c0-8b9e-bb290011dc66)))
        (fields ((job integer) (source integer) (version integer) (scope integer)
                 (path text) (request_id text) (maximum integer) (title text)
                 (build text) (decision text) (program_grant integer)
                 (state text) (outcome text) (remaining integer)))
        (policy ((read readers)))))))
    (relationships nil)))
(set address "@assistant--read--budgeted_title")
(export address)

(define-function lookup (graph kind id)
  (let row (cwr/find--record graph (cwr/create--ref graph kind id)
                             (first (cwr/get--graph-state graph)))
    (when (drop row 4) (first (drop row 3)))))

(define-function row (graph kind id data owner)
  (list (cwr/create--ref graph kind id) data (list owner)))

(define-function valid-key? (value)
  (and value (string? value) (<= (length value) 64)
       (all? value (function (c)
         (contains? "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-" c)))))

(define-function configure (graph writer directory config)
  (with ((issuer decision start end run build) config
         owner (first (cwr/resolve--session writer))
         grant (record/create 'issuer issuer 'decision decision 'valid_from start 'expires_at end
                   'recipient "assistant" 'scope run 'capability "read-title" 'build build)
         saved (lookup graph 'title-grant 1))
    (unless (and (= issuer (symbol-to-text owner)) (valid-key? decision)
                 (integer? start) (>= start 0) (integer? end) (> end start)
                 (string? build) (= (length build) 64) (get run directory))
      (error 'invalid-title-policy))
    (if saved
        (unless (= grant saved) (error 'changed-title-policy))
        (do
          (budget/ensure writer)
          (cwr/define--entities writer schema '(budget-setup))
          (cwr/commit--entities graph (list (row graph 'title-grant 1 grant owner)))))
    (list "ready")))
(export configure)

(define-function authorized? (graph directory actor room now)
  (let program (lookup graph 'title-grant 1)
    (and program (identical? actor 'assistant) (integer? now)
         (= "open" (first (drop (get room directory) 4)))
         (<= (record/get program 'valid_from) now) (< now (record/get program 'expires_at))
         (= (record/get program 'recipient) "assistant")
         (= (record/get program 'capability) "read-title")
         (contains? (room-store/ancestry directory room) (record/get program 'scope)))))
(export authorized?)
```

## Count each operation once

Only a newly committed claim permits the host to launch the child.
The claim makes retries safe. It carries no monetary or step reservation.

```rbel code
(define-function charges (graph)
  (with (records (second (cwr/get--graph-state graph)) result nil)
    (while records
      (let (ref version readers data . meta) (bel/pop records)
        (when (and meta (pair? ref) (identical? 'title-charge (second ref))
                   (not (get (third ref) result)))
          (bel/push (list (third ref) data) result))))
    result))

(define-function offer ()
  (record/create "address" address
    "description" "Read the active conversation title with a bounded RBel program. Reuse the same request_id and max_steps to retry this turn."
    "input" '(("request_id" (("type" "string") ("required" t)))
              ("max_steps" (("type" "integer") ("required" t))))
    "output" '(("request_id" "string") ("state" "string") ("title" "string")
               ("spent" "integer"))
    "progress" 'null))
(export offer)

(define-function receipt (data)
  (with (done (= (record/get data 'state) "settled")
         outcome (if done (record/get data 'outcome) "pending"))
    (list 200 (append
      (record/create "request_id" (record/get data 'request_id) "state" outcome)
      (when done (record/create "spent" (- (record/get data 'maximum) (record/get data 'remaining))))
      (when (= outcome "settled") (record/create "title" (record/get data 'title)))))))

(define-function save (graph id data (optional reading))
  (let owner (text-to-symbol (record/get (lookup graph 'title-grant 1) 'issuer))
    (cwr/commit--entities graph
      (append (list (row graph 'title-charge id data owner))
        (when reading
          (list (budget/usage-row graph owner (record/get data 'scope) address id
                  (- (record/get data 'maximum) (record/get data 'remaining)))))))))

(define-function request (graph directory parent source version room fields)
  (with (key (record/get fields 'request_id) maximum (record/get fields 'max_steps)
         job (third parent) ledger (charges graph)
         entry (find ledger (function ((id item))
                  (and (= (record/get item 'job) job) (= (record/get item 'request_id) key))))
         old (second entry)
         path (room-store/ancestry directory room)
         grant (lookup graph 'title-grant 1))
    (unless (and (= (length fields) 2) (valid-key? key)
                 (integer? maximum) (> maximum 0) (<= maximum 1000000000))
      (error 'invalid-input))
    (if old
        (if (and (= (record/get old 'maximum) maximum) (= (record/get old 'source) source)
                 (= (record/get old 'version) version) (= (record/get old 'path) (to-text path))
                 (= (record/get old 'build) (record/get grant 'build)))
            (receipt old) (error 'request-id-conflict))
        (with (id (+ 1 (first (cwr/get--graph-state graph)))
               title (second (get room directory))
               build (record/get grant 'build)
               data (record/create 'job job 'source source 'version version 'scope room
                      'path (to-text path) 'request_id key 'maximum maximum 'title title
                      'program_grant 1 'build build 'decision (record/get grant 'decision)
                      'state "claimed" 'outcome "pending" 'remaining 0))
          (save graph id data)
          (list "launch-title" id maximum title build)))))
(export request)
```

## Save usage before delivery

The host validates the meter reading against the original run. Commit
the measurement and one usage row in the same graph version. Recovery
can finish delivery without producing a second measurement. A missing
reading leaves a pending operation with unknown usage.

```rbel code
(define-function measure (graph id source reading)
  (with (old (lookup graph 'title-charge id)
         (outcome remaining value build) reading)
    (unless (and old (= (record/get old 'source) source)
                 (= (record/get old 'build) build)
                 (contains? '("settled" "exhausted" "failed") outcome)
                 (integer? remaining) (>= remaining 0) (<= remaining (record/get old 'maximum))
                 (or (not (= outcome "settled")) (= value (record/get old 'title)))
                 (or (not (= outcome "exhausted")) (= 0 remaining)))
      (error 'invalid-title-reading))
    (if (= "claimed" (record/get old 'state))
        (save graph id (record/with old 'state "measured" 'outcome outcome 'remaining remaining) t)
        (unless (and (contains? '("measured" "settled") (record/get old 'state))
                     (= (record/get old 'outcome) outcome) (= (record/get old 'remaining) remaining))
          (error 'conflicting-title-reading)))
    (list "recorded")))
(export measure)

(define-function settle (graph id)
  (let old (or (lookup graph 'title-charge id) (error 'unknown-title-claim))
    (when (= "measured" (record/get old 'state))
      (save graph id (record/with old 'state "settled")))
    (list "ready")))
(export settle)

(define-function recover (graph)
  (each (id item) (charges graph)
    (when (= "measured" (record/get item 'state))
      (settle graph id)))
  (list "ready"))
(export recover)
```
