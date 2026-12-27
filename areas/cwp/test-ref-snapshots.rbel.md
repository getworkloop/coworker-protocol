# References in a graph snapshot

A reviewer follows a citation to a reminder rule that changed after a
discussion. The [Ref proposal](proposals.rbel.md#the-cwp-reference-ref)
allows a checkpoint. These examples propose that it selects the whole
graph. Keep each hop in the selected snapshot, even if newer data exists.
Apply current access limits before returning historical information.

Run both examples from the repository root.

```sh
coworkers/bin/rbel test --dir areas/cwp intent-citation visible-work
```

RBel runs the queries against two small in-memory graphs. We supply the
snapshots and permissions. The examples leave URL parsing, storage and
grant enforcement to the host.

## Which reminder rule did the discussion cite?

The discussion cites constraint c7. The team changes its value from weekly
to monthly and inserts c8 before it. The citation keeps its stable key.
Each relative ref pairs a resource path with a list of field keys. The
example uses nonempty values so a failed lookup can return nil. A
missing citation leaves no target to follow.

```rbel example=intent-citation
(do
  (set discussion '((citation ((intents i42) (constraints c7)))))
  (define-function create-snapshot (intents)
    (list (list 'conversations (list (list 'd12 discussion)))
          (list 'intents intents)))
  (set history
    (list (list 'cp123 (create-snapshot '((i42 ((constraints ((c7 weekly))))))))
          (list 'cp456 (create-snapshot '((i42 ((constraints ((c8 daily) (c7 monthly)))))
                                   (i43 published))))))
  (define-function field (rows key) (second (get key rows)))
  (define-function descend (value keys)
    (if keys (descend (field value (first keys)) (rest keys))
        value))
  (define-function resolve (view ref)
    (when ref (descend (descend view (first ref)) (second ref))))
  (define-function read-at (allowed checkpoint query)
    (if (not allowed) 'denied
        (let view (field history (if (= checkpoint 'live) 'cp456 checkpoint))
          (if view (or (query view) 'absent) 'unavailable))))
  (define-function citation (view)
    (resolve view '((conversations d12) (citation))))
  (define-function follow (view) (resolve view (citation view)))
  (define-function later (view) (resolve view '((intents i43) ())))
  'ready)
=> ready

(read-at t 'cp123 citation)
=> ((intents i42) (constraints c7))

(read-at t 'cp123 follow)
=> weekly

(read-at t 'live follow)
=> monthly

(follow '((conversations ((d12 nil)))))
=> nil

(read-at t 'cp123 later)
=> absent

(read-at t 'live later)
=> published

(read-at t 'cp122 follow)
=> unavailable

(read-at nil 'cp123 follow)
=> denied

(read-at nil 'live follow)
=> denied
```

## Which work advances Engineering's traceability outcome?

The scheduling trial permits one reminder per request at cp123. At cp456
the draft permits two and a new branch proposes a second reminder. An
updated draft gives nobody permission to schedule more work.

Each row carries a ref, audience, label and optional links. A reader needs
current membership in the row's snapshot audience. A trial member can see
the objective and trial. A reviewer can also see the private test. Changes
to the objective label expose any accidental hop to the latest snapshot.

Only children store links. Scan the visible rows once for contributions
to this particular outcome. Count a child once even if it repeats a link.
Ignore discussions and contributions to other outcomes. Follow a selected
child back through the same view. Hidden and missing rows both return
`unavailable`.

```rbel example=visible-work
(do
  (set objective '((intents engineering) (outcomes traceability))
       trial '((intents i42) ())
       private-test '((branches private-test) ())
       proposal '((branches two-reminders) ())
       member '(trial)
       reviewer '(trial private))
  (define-function create-work-row (key group value)
    (list key group value (list 'advances (list objective))))
  (define-function create-graph (revision limit extra)
    (list (list objective 'trial revision)
          (list trial 'trial limit
                (list 'advances (list '((intents engineering) (outcomes other))
                                      objective objective)))
          (create-work-row private-test 'private 'restricted)
          (list '((conversations design) ()) 'trial 'discussion
                (list 'discusses (list objective)))
          (list '((intents unrelated) ()) 'trial 'unrelated
                '(advances (((intents engineering) (outcomes other)))))
          extra))
  (set snapshots
    (list (list 'cp123 (create-graph 'trace-v1 'limit-one
                         (create-work-row '((branches sealed) ()) 'sealed 'hidden)))
          (list 'cp456 (create-graph 'trace-v2 'limit-two
                         (create-work-row proposal 'trial 'proposed)))))
  (define-function inspect-at (groups checkpoint query)
    (let entry (get checkpoint snapshots)
      (if entry
          (query (filter (second entry)
                         (function (row) (contains? groups (second row)))))
          'unavailable)))
  (define-function describe (row) (list (first row) (third row)))
  (define-function advances? (row)
    (contains? (second (get 'advances (drop row 3))) objective))
  (define-function discover (view)
    (if (get objective view)
        (map (filter view advances?) describe)
        'unavailable))
  (define-function back (view child)
    (let source (get child view)
      (let target (and source (advances? source) (get objective view))
        (if target (describe target) 'unavailable))))
  'ready)
=> ready

(inspect-at member 'cp123 discover)
=> ((((intents i42) nil) limit-one))

(inspect-at reviewer 'cp123 discover)
=> ((((intents i42) nil) limit-one) (((branches private-test) nil) restricted))

(inspect-at member 'cp456 discover)
=> ((((intents i42) nil) limit-two) (((branches two-reminders) nil) proposed))

(inspect-at reviewer 'cp456 discover)
=> ((((intents i42) nil) limit-two) (((branches private-test) nil) restricted) (((branches two-reminders) nil) proposed))

(inspect-at member 'cp123 (function (v) (back v trial)))
=> (((intents engineering) (outcomes traceability)) trace-v1)

(inspect-at member 'cp456 (function (v) (back v trial)))
=> (((intents engineering) (outcomes traceability)) trace-v2)

(inspect-at reviewer 'cp123 (function (v) (back v private-test)))
=> (((intents engineering) (outcomes traceability)) trace-v1)

(inspect-at member 'cp123 (function (v) (back v private-test)))
=> unavailable

(inspect-at reviewer 'cp123 (function (v) (back v proposal)))
=> unavailable

(inspect-at member 'cp456 (function (v) (back v proposal)))
=> (((intents engineering) (outcomes traceability)) trace-v2)

(inspect-at '(private) 'cp123 (function (v) (back v private-test)))
=> unavailable

(inspect-at nil 'cp123 discover)
=> unavailable

(inspect-at reviewer 'cp122 discover)
=> unavailable
```
