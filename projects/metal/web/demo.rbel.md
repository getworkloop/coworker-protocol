# A local projection host

Open the memo's synthetic graph once. The five server listeners bind to
preconfigured sessions. Only this process has the graph and grant handles.

```rbel code
(namespace web)
(require "~@/areas/cwp/memos/task-views.rbel.md")
(set graph (planning/create--graph))
(set manager (cwr/open--session graph 'lee))
(set seeded (planning/write--project manager
  'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000040
  "Launch" nil))
(set drafted (cwr/mutate--entity manager planning/item 'draft
  (record/create 'project planning/project 'summary "Build the release" 'reviewer 'pat)
  '(manage)
  'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041
  'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000042))
```

The only actionable entity in this fixture is the known draft. Bind it
directly, never by summary or row position. These hints and picker choices
belong to the pack. CWR independently checks the committed links and grants.

```rbel code
(set candidates '((~coworker ("Choose coworker" sam pat))))
(set revisions
  '((assign cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000043)
    (complete cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000044)))
(define-function available? (actor data name)
  (if (= name 'assign) (and (= actor 'lee) (= 'ready (record/get data 'status)))
      (= name 'complete) (and (= actor (record/get data 'assignee))
                              (= 'assigned (record/get data 'status)))))
(set bindings '((lee (manage) ~project-page)
                (sam (work) ~assigned-work)
                (pat (review) ~project-page)
                (sam (work) ~compact-work)
                (pat (review) ~assigned-work)))
```

Lower the same declarations used by the i2 compiler to a sequence of
display controls. Missing fields stay missing. A present empty link
can display its declared fallback.

```rbel code
(define-function view (key) (record/get task-views/views key))
(define-function choices (spec)
  (let picker (second (first (record/get spec 'input)))
    (when picker (record/get candidates (second picker)))))
(define-function controls (actor root value)
  (let result (list (list "session" (to-text actor)))
    (define-function emit (entry) (bel/push entry result))
    (define-function rows (options values)
      (unless values (emit (list "empty" (record/get options 'empty))))
      (each data values (draw (view (record/get options 'row)) data)))
    (define-function draw (spec data)
      (each (key widget) (record/get spec 'body)
        (when (get key data)
          (with (kind (if (pair? widget) (first widget) widget)
                 options (when (pair? widget) (rest widget))
                 raw (record/get data key))
            (if (= kind 'list) (rows options raw)
                (emit (list (to-text kind)
                            (if raw (to-text raw) (record/get options 'when-empty ""))
                            (record/get options 'label "")))))))
      (each (name action) (record/get spec 'actions)
        (when (available? actor data name)
          (with (label (record/get action 'label) menu (choices action))
            (emit (append (list "action" label (to-text name)
                          (record/get (record/get action 'pending) 'label label))
                          (when menu (prepend (map (rest menu) to-text) (first menu)))))))))
    (if (record/get root 'row) (rows root value) (draw root value))
    (reverse result)))
```

Keep a separate last delivery for every authorized projection. A write
request carries a public action name and at most one picker value.
Resolve the invocation and parameter names from the checked row.

```rbel code
(define-function listen ((person grants name))
  (with (session (cwr/open--session graph person)
         actor (first (cwr/resolve--session session))
         plan (task-views/compile name) latest nil
         close (i2/subscribe--view session grants plan
                 (function (status at value)
                   (set latest (when (= status 'ok) (controls actor (view name) value))))
                 (unless (second plan) (third planning/project))))
    (function (request)
      (if (not request) latest
          (with ((id value) request
                 root (view name)
                 nested (first (filter (record/get root 'body)
                           (function ((key widget))
                             (and (pair? widget) (= 'list (first widget))))))
                 row (record/get root 'row (record/get (rest (second nested)) 'row))
                 actions (record/get (view row) 'actions)
                 spec (second (first (filter actions
                        (function ((key action)) (= id (to-text key))))))
                 call (record/get spec 'invoke)
                 menu (choices spec)
                 picked (first (filter (rest menu) (function (ref) (= value (to-text ref)))))
                 inputs (when picked (record/create (first (first (record/get spec 'input))) picked))
                 parameters (map (rest call) (function ((key source))
                               (list key (record/get inputs (second source))))))
            (unless (and call (if menu picked (= value ""))) (error 'invalid-input))
            (cwr/mutate--entity session planning/item (first call) parameters grants
                                (record/get revisions (first call)))
            'ok)))))
(set listeners (map bindings listen))
(set schema (list (json/schema/types/array)
              (json/schema/items (json/schema/types/array)
                (json/schema/items (json/schema/types/string)))))
(define-function report (status)
  (rbel/write-text (append (to-text status) (list \lf)) rbel/stdout)
  (each read listeners
    (rbel/write-text (append (json/encode (read nil) schema) (list \lf)) rbel/stdout)))
(do (report 'ready)
    (bel/whilet line (rbel/read-line rbel/stdin)
      (with ((slot id value) (json/decode line)
             handler (record/get (bel/map list '("0" "1" "2" "3" "4") listeners) slot)
             before (cwr/get--graph-state graph)
             outcome (try reason (handler (list id value)) reason 'ok))
        (unless (or (= outcome 'ok) (identical? before (cwr/get--graph-state graph)))
          (error 'unexpected-write))
        (cwr/drain--reads)
        (report outcome))))
```
