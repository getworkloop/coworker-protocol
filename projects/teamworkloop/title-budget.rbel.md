# Meter the current conversation's title

This optional worker action runs one registered RBel program. The host
chooses its receiver, bounded Wasm build and input. The graph chooses
the title, payer and limits. The worker supplies a retry key and maximum.
Only the host's store pipe can install policy or report a measurement.

## Private records

One owner-approved decision fixes all limits and both permissions. A
grant to run the reader and a grant to spend are checked independently.
The configuration is immutable in this first version. Refuse changed
settings on reopen, including a change of program build.

```rbel code
(namespace title)
(require "~cwr")
(require "~@/directory.rbel.md")
(set schema
  '((types
     ((title-budget
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc51)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc51@01a2d419-4216-77c0-8b9e-bb290011dc52)))
        (fields ((scope integer) (ceiling integer) (unit text) (decision text)
                 (issuer text) (valid_from integer) (expires_at integer)))
        (policy ((read readers)))))
      (title-grant
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc53)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc53@01a2d419-4216-77c0-8b9e-bb290011dc54)))
        (fields ((decision text) (issuer text) (recipient text) (scope integer)
                 (capability text) (build text) (valid_from integer) (expires_at integer)))
        (policy ((read readers)))))
      (title-charge
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc55)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc55@01a2d419-4216-77c0-8b9e-bb290011dc56)))
        (fields ((job integer) (source integer) (version integer) (scope integer)
                 (path text) (request_id text) (maximum integer) (title text)
                 (build text) (decision text) (program_grant integer) (spend_grant integer)
                 (state text) (outcome text) (remaining integer) (spendable integer)))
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
  (with ((issuer decision start end run draw limits build) config
         owner (first (cwr/resolve--session writer))
         base (record/create 'issuer issuer 'decision decision 'valid_from start 'expires_at end)
         grant (function (id scope permission)
           (row graph 'title-grant id
             (record/with base 'recipient "assistant" 'scope scope 'capability permission 'build build) owner)))
    (unless (and (= issuer (symbol-to-text owner)) (valid-key? decision)
                 (integer? start) (>= start 0) (integer? end) (> end start)
                 (string? build) (= (length build) 64) limits (get run directory) (get draw directory)
                 (all? limits (function ((scope limit))
                   (and (get scope directory) (integer? limit) (> limit 0) (<= limit 1000000000)))))
      (error 'invalid-title-policy))
    (let rows (append (list (grant 1 run "read-title") (grant 2 draw "spend-steps"))
                      (map limits (function ((scope limit))
                        (row graph 'title-budget scope
                          (record/with base 'scope scope 'unit "rbel_wasm_dispatch" 'ceiling limit) owner))))
      (if (lookup graph 'title-grant 1)
          (unless (and (all? rows (function ((ref data readers))
                         (= data (lookup graph (second ref) (third ref)))))
                       (all? directory (function (entry)
                         (or (get (first entry) limits)
                             (not (lookup graph 'title-budget (first entry)))))))
            (error 'changed-title-policy))
          (do
            (cwr/define--entities writer schema '(title-setup))
            (cwr/commit--entities graph rows))))
    (list "ready")))
(export configure)
```

## Count each operation once

Each scope sees its own ceiling less all open claims and settled charges
in its subtree. The directory currently has immutable parent links.
Keep the path with the claim and reject a changed path on replay.
A missing ceiling closes that path.

```rbel code
(define-function charges (graph)
  (with (records (second (cwr/get--graph-state graph)) result nil)
    (while records
      (let (ref version readers data . meta) (bel/pop records)
        (when (and meta (pair? ref) (identical? 'title-charge (second ref))
                   (not (get (third ref) result)))
          (bel/push (list (third ref) data) result))))
    result))

(define-function cost (data)
  (with (state (record/get data 'state) maximum (record/get data 'maximum))
    (if (= state "denied") 0
        (= state "settled") (- maximum (record/get data 'remaining))
        maximum)))

(define-function available (graph directory ledger path)
  (let least nil
    (each scope path
      (with (policy (lookup graph 'title-budget scope)
             free (or (record/get policy 'ceiling) 0))
        (each entry ledger
          (with (data (second entry) route (room-store/ancestry directory (record/get data 'scope)))
            (unless (= (to-text route) (record/get data 'path)) (error 'changed-budget-path))
            (when (contains? route scope) (set free (- free (cost data))))))
        (when (or (not least) (< free least)) (set least free))))
    least))

(define-function valid-at? (policy now)
  (and policy (<= (record/get policy 'valid_from) now) (< now (record/get policy 'expires_at))))

(define-function authorized? (graph directory actor room now)
  (and (identical? actor 'assistant) (integer? now)
       (let path (room-store/ancestry directory room)
         (with (program (lookup graph 'title-grant 1)
                spend (lookup graph 'title-grant 2))
           (and (= "open" (first (drop (get room directory) 4)))
                (valid-at? program now) (valid-at? spend now)
                (= (record/get program 'recipient) "assistant")
                (= (record/get spend 'recipient) "assistant")
                (= (record/get program 'capability) "read-title")
                (= (record/get spend 'capability) "spend-steps")
                (= (record/get program 'build) (record/get spend 'build))
                (contains? path (record/get program 'scope))
                (contains? path (record/get spend 'scope))
                (= (record/get program 'decision) (record/get spend 'decision))
                (all? path (function (n)
                  (let policy (lookup graph 'title-budget n)
                    (and (valid-at? policy now)
                         (= (record/get policy 'decision) (record/get spend 'decision)))))))))))
(export authorized?)
```

## Bind the request to the current response

The response ID, action and request ID name one operation in this graph.
Only a newly committed claim yields a launch instruction on the private
pipe. The host never forwards that instruction to a worker.

```rbel code
(define-function offer ()
  (record/create "address" address
    "description" "Read the active conversation title with a bounded RBel program. Reuse the same request_id and max_steps to retry this turn."
    "input" '(("request_id" (("type" "string") ("required" t)))
              ("max_steps" (("type" "integer") ("required" t))))
    "output" '(("request_id" "string") ("state" "string") ("title" "string")
               ("spent" "integer") ("released" "integer") ("spendable" "integer"))
    "progress" 'null))
(export offer)

(define-function receipt (data)
  (with (state (record/get data 'state)
         done (= state "settled")
         outcome (if done (record/get data 'outcome) (= state "denied") "denied" "pending"))
    (list 200 (append
      (record/create "request_id" (record/get data 'request_id)
                     "state" outcome "spendable" (record/get data 'spendable))
      (when done (record/create "spent" (cost data) "released" (record/get data 'remaining)))
      (when (= outcome "settled") (record/create "title" (record/get data 'title)))))))

(define-function save (graph id data)
  (let owner (text-to-symbol (record/get (lookup graph 'title-grant 2) 'issuer))
    (cwr/commit--entities graph (list (row graph 'title-charge id data owner)))))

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
        (with (free (available graph directory ledger path)
               admit (<= maximum free)
               id (+ 1 (first (cwr/get--graph-state graph)))
               title (second (get room directory))
               build (record/get grant 'build)
               data (record/create 'job job 'source source 'version version 'scope room
                      'path (to-text path) 'request_id key 'maximum maximum 'title title
                      'program_grant 1 'spend_grant 2 'build build 'decision (record/get grant 'decision)
                      'state (if admit "claimed" "denied") 'outcome "pending" 'remaining 0
                      'spendable (if admit (- free maximum) free)))
          (save graph id data)
          (if admit (list "launch-title" id maximum title build) (receipt data))))))
(export request)
```

## Recover a terminal reading before resuming work

The trusted meter reports remaining dispatches over a private host event.
The graph already holds the exact title snapshot, so a successful result
must match it. Record the measurement before releasing any capacity.
If the reading never arrives, the claim continues to hold its maximum.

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
        (save graph id (record/with old 'state "measured" 'outcome outcome 'remaining remaining))
        (unless (and (contains? '("measured" "settled") (record/get old 'state))
                     (= (record/get old 'outcome) outcome) (= (record/get old 'remaining) remaining))
          (error 'conflicting-title-reading)))
    (list "recorded")))
(export measure)

(define-function settle (graph directory id)
  (let old (or (lookup graph 'title-charge id) (error 'unknown-title-claim))
    (when (= "measured" (record/get old 'state))
      (with (path (room-store/ancestry directory (record/get old 'scope))
             free (available graph directory (charges graph) path))
        (save graph id (record/with old 'state "settled"
                         'spendable (+ free (record/get old 'remaining))))))
    (list "ready")))
(export settle)

(define-function recover (graph directory)
  (each (id item) (charges graph)
    (when (= "measured" (record/get item 'state))
      (settle graph directory id)))
  (list "ready"))
(export recover)
```
