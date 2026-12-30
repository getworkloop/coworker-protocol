# Project and task views

A view describes what a reader sees and which actions they can take.
The project page shows how much work remains. A coworker’s assigned
list shows just their open assignments. Both use the same task row.

This draft proposes a vocabulary for views. The [walkthrough](#watch-the-project)
runs the [task example](task-entity.rbel.md) against CWR and checks the
records a renderer would receive. The examples use RBel to build the
selections. Generating them with i2 and drawing controls in Desktop
are open work.

Run the examples from the repository root.

```sh
coworkers/bin/rbel test --dir areas/cwp/memos task-views
```

## Task row

The row names the task properties it displays. A coworker with access
to an empty assignee link sees “Unassigned”. A reader who cannot see
the link gets no label. The same rule hides a private summary.

```rbel code
(namespace task-views)
```

```rbel code bind=row-body
'((summary text)
  (status badge)
  (assignee (person (when-empty "Unassigned"))))
```

### Assign and complete

Lee chooses a coworker. The picker supplies `to` to the task’s `assign`
mutation. Sam can complete an assigned task without supplying any input.
The target is the row’s entity, even when the list changes order.

```rbel code bind=actions
'((assign ((label "Assign") (input ((to (picker ~coworker))))
           (invoke (assign (to (input to))))))
  (complete ((label "Complete") (invoke (complete))
             (pending ((disable complete) (label "Completing…"))))))
```

The proposed `available-actions` binding comes from the server for
this actor and task revision. Until it arrives, show no controls.
CWR checks the grant, committed relationship and transition again on
every write. Pat’s completion grant alone cannot make Pat the assignee.

```rbel code bind=task-row
(record/create 'name '~task-row
               'entity '~task
               'body row-body
               'actions actions)
```

## Project page

The project owns the heading and the derived count. Each backlog item
uses `~task-row` in the order the project provides. A hidden count
leaves the heading intact. Only a visible zero means no work remains.

```rbel code bind=project-page
'((name ~project-page)
  (entity ~project)
  (body ((name heading)
         (remaining-count (number (label "Remaining")))
         (backlog (list (row ~task-row) (order relationship)
                        (empty "No visible tasks"))))))
```

## Assigned work

The task’s [assigned-work index](task-entity.rbel.md#assigned-work)
matches both the current coworker and the assigned status. The session
supplies `actor`. The view asks for summary order with a stable entity
identity as the tie breaker. Ordering only uses authorized values.

```rbel code bind=assigned-work
'((name ~assigned-work)
  (entity ~task)
  (where ((assignee actor) (status assigned)))
  (order ((summary ascending) (identity ascending)))
  (row ~task-row)
  (empty "You have no assigned tasks"))
```

## Graph-authored views

A graph can compose a view from the same records as a pack. This
project team wants a compact row that shows only status. It gives
the row a local name and chooses it for its own assigned list.

```rbel code bind=compact-row
'((name ~compact-row) (entity ~task) (body ((status badge))))
```

```rbel code bind=compact-list
(record/with assigned-work 'name '~compact-work 'row '~compact-row)
```

The proposed publisher resolves names in the graph’s scope and pins
view and entity revisions together. It validates the allowed controls,
properties and named mutations before publication. A graph author
supplies data. The renderer never evaluates graph-supplied code.
A saved view carries no grants.

```rbel code bind=views
(map (list task-row project-page assigned-work compact-row compact-list)
  (function (view) (list (record/get view 'name) view)))
```

```rbel code
(export views)
```

## Select the row

A row’s visible controls supply its selection. The published task
supplies the types and relationship revisions. Removing a control
also removes its data requirement.

```rbel code
(require "~@/areas/cwp/memos/task-entity.rbel.md")

(define-function row-selection (name)
  (with (view (record/get views name)
         task planning/published-task
         fields (record/get task 'fields)
         links (record/get task 'relationships))
    (unless (= (record/get view 'entity) '~task) (error 'unknown-task-view))
    (prepend
      (map (record/get view 'body)
        (function ((key control))
          (or (get key fields)
              (when (get key links)
                (list key (record/get links key)
                      (cwp/revision-ref (cwp/published-relationship task key))))
              (error 'unknown-task-property))))
      (cwp/revision-ref task))))
(export row-selection)
```

The compact list requests only status. The full row also needs the
summary and the assignee. Neither asks for the manager or reviewer.

```rbel example=view-selection
(map '(~assigned-work ~compact-work)
  (function (name)
    (let view (record/get task-views/views name)
      (map (rest (task-views/row-selection (record/get view 'row))) first))))
=> ((summary status assignee) (status))
```

## Watch the project

The following adapter handles the project page’s heading, number and
ordered list. It reads the inverse relationship from the published
task and embeds the row’s selection in a single project query.

```rbel code
(define-function project-query ()
  (with (project (record/get (record/get planning/publication 'types) 'project)
         link (cwp/published-relationship planning/published-task 'project))
    (list 'entity-query '(id uuid)
      (prepend
        (map (record/get project-page 'body)
          (function ((key control))
            (if (= key (record/get link 'ordered-many))
                (list key 'ordered-many (cwp/revision-ref link)
                      (record/get link 'inverse-one)
                      (row-selection (record/get (rest control) 'row)))
                (or (get key (record/get project 'fields))
                    (list key (record/get (record/get (record/get project 'derived) key) 'type))))))
        (cwp/revision-ref project)))))
```

Sam’s subscription uses the same row. Its filter matches the index
in declaration order. This example has one task, so it exercises
membership and leaves multi-row sorting to the proposed renderer.

```rbel code
(define-function assigned-query (view)
  (list 'entity-query (prepend (map (record/get view 'where) first) 'where)
        (row-selection (record/get view 'row))))

(define-function bindings (view actor)
  (map (record/get view 'where)
    (function ((key value)) (list key (if (= value 'actor) actor value)))))
```

Lee and Sam subscribe before the project exists. The task example
creates the project, drafts a task, assigns it, rejects Pat’s request
and accepts Sam’s completion. The callbacks capture actual deliveries.
Cancel both subscriptions when the views close.

```rbel code
(define-function watch ()
  (with (graph (planning/create--graph)
         lee (cwr/open--session graph 'lee)
         sam (cwr/open--session graph 'sam)
         pat (cwr/open--session graph 'pat)
         id '((id "01940000-0000-7000-8000-000000000032"))
         page (project-query)
         pages nil rows nil
         close-page (cwr/subscribe--entity-query lee '(manage) page id
                      (function (status at value) (bel/push (list status at value) pages)))
         close-list (cwr/subscribe--entity-query sam '(work) (assigned-query assigned-work)
                      (bindings assigned-work 'sam)
                      (function (status at value) (bel/push (list status at value) rows)))
         story (planning/run--story graph))
    (close-list)
    (close-page)
    (record/create 'pages (reverse pages) 'rows (reverse rows) 'story story
                   'review (cwr/execute--entity-query pat '(review) page id))))
(set observations nil)
(define-function result (key)
  (unless observations (set observations (watch)))
  (record/get observations key))
(export result)
```

## What changes on screen

Sam’s list starts empty. Assignment adds the task at checkpoint 3.
Pat’s denied completion produces no event. Sam’s successful completion
removes the row at checkpoint 4.

```rbel example=view-assigned-list
(task-views/result 'rows)
=> ((ok 0 nil)
    (ok 3 (((summary "Build the release") (status assigned) (assignee sam))))
    (ok 4 nil))
```

Lee’s page starts without a project. The project appears empty, then
the draft arrives. Assignment changes the row without changing the
count. Completing the task leaves it in the project’s backlog.

```rbel example=view-project
(map (task-views/result 'pages)
  (function ((status at page))
    (let row (first (record/get page 'backlog))
      (list status at (record/get page 'remaining-count 'absent)
            (record/get row 'status) (record/get row 'assignee 'absent)))))
=> ((ok 0 absent nil absent)
    (ok 1 0 nil absent)
    (ok 2 1 ready nil)
    (ok 3 1 assigned sam)
    (ok 4 0 done sam))
```

Pat can open the project. The empty list describes what Pat can see.
The missing count prevents the header from claiming all work is done.

```rbel example=view-reviewer
(task-views/result 'review)
=> ((name "Launch") (backlog nil))
```

## Loading, empty and unavailable

The first delivery ends loading. A successful empty list has its own
message. If access disappears, discard the prior rows before showing
the error. Closing a view cancels its subscription.

```rbel code
(define-function list-state (view delivery)
  (if (not delivery) '(loading "Loading tasks…")
      (not (= (first delivery) 'ok)) '(unavailable "Tasks unavailable" retry)
      (not (third delivery)) (list 'empty (record/get view 'empty))
      (list 'ready (length (third delivery)))))
(export list-state)
```

The last input simulates loss of access after a populated result.

```rbel example=view-list-states
(let events (task-views/result 'rows)
  (map (list nil (first events) (second events) '(unavailable 4 nil))
    (function (event)
      (task-views/list-state (record/get task-views/views '~assigned-work) event))))
=> ((loading "Loading tasks…") (empty "You have no assigned tasks")
    (ready 1) (unavailable "Tasks unavailable" retry))
```

## Pending actions

An optimistic change belongs to the control that submitted it. Keep
the row and count at their last authorized values while the button
shows “Completing…”. A rejection clears the pending label and restores
the action if it is still available. A successful response leaves the
button disabled until the corresponding live result arrives.

```rbel code
(define-function button (view action available phase)
  (let spec (record/get (record/get view 'actions) action)
    (when (and spec (contains? available action))
      (if (contains? '(sending accepted) phase)
          (list 'disabled (record/get (record/get spec 'pending) 'label
                                      (record/get spec 'label)))
          (list 'enabled (record/get spec 'label))))))
(export button)
```

The following example supplies the proposed action hints explicitly.
The denial itself comes from Pat’s real CWR request. Revocation always
wins over a local pending state.

```rbel example=view-actions
(with (row (record/get task-views/views '~task-row)
       story (task-views/result 'story))
  (list (task-views/button row 'assign '(assign) 'idle)
        (task-views/button row 'complete '(complete) 'sending)
        (task-views/button row 'complete '(complete) 'denied)
        (task-views/button row 'complete nil 'sending)
        (first (record/get story 'rejected))))
=> ((enabled "Assign") (disabled "Completing…") (enabled "Complete") nil denied)
```

## Decisions for review

- Should graph authors publish views as CWP entities or as separate pack
  declarations? Who can replace a graph’s default project page?
- Should i2 request the entity identity and revision for every actionable
  row? A summary and a list position cannot identify a mutation target.
- Should CWR return action availability with the projection? The picker
  also needs an authorized source of candidate coworkers.
- Should the live result carry a mutation receipt so Desktop can clear
  only the matching pending action when replies arrive out of order?
