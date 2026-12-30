# Task

A task is a piece of work in a project’s backlog. A manager assigns it
to a coworker. The assignee completes it. A reviewer can follow its
progress without seeing the work description.

Each `bind=` fence names one part of the [task definition](#task-definition).
The [publication example](#publish-the-task) shows how those parts fit
together once the pack resolves each name. CWR runs the published
rules in a team graph.

Run the [reader views](#check-the-reader-views), live subscriptions
and historical reads together from the repository root. The
[restart example](task-replay.rbel.md) repeats the reads in a second
process using a SQLite log.

```sh
coworkers/bin/rbel test --dir areas/cwp/memos task-entity
```

## Identity

The planning pack resolves `~task` locally and exports it as
`~planning/task`. The quote keeps the name as a symbol until the pack
resolves it. Inside a quoted list, the same quote covers every name.

The pack assigns one UUIDv7 to the logical task type and another to
each published definition. It saves these refs so rebuilding the pack
or installing it in another graph preserves them. A record or compiled
query pins the definition it used. Current access restrictions still
apply to older records.

```rbel code
(namespace planning)
```

```rbel code bind=type-name
'~task
```

## Fields

Fields are named properties of an entity. Each field has a type that
determines which values it can hold. A task’s `summary` holds text,
and its `status` can be `ready`, `assigned` or `done`.

```rbel code bind=fields
'((summary text)
  (status (enum ready assigned done)))
```

## Relationships

Relationships connect entities. Each declaration names a link, says
how many targets it can have and identifies the target type. A task
belongs to one project and has one manager. It can also have one
assignee and one reviewer.

An optional `inverse` gives the target a name for the same connection.
The project exposes its tasks through `backlog`, in priority order.
Creating a task adds it to that backlog in the same commit. The coworker
links expose no reverse traversal.

```rbel code bind=relationships
'((project (one ~project) (inverse (ordered-many backlog)))
  (manager (one ~coworker))
  (assignee (optional-one ~coworker))
  (reviewer (optional-one ~coworker)))
```

## Derived fields

Derived fields calculate values from other fields and relationships.
A task’s `pending?` reads its status. Completing the task changes the
status to `done`, so `pending?` becomes false.

```rbel code bind=pending?
'((type boolean)
  (value (!= status (constant done))))
```

The project follows its `backlog` relationship to count tasks whose
`pending?` is true. An empty backlog gives zero. If the reader lacks
access to a dependency, the project omits the count.

```rbel code bind=remaining-count
'((type integer)
  (value (count (filter backlog pending?))))
```

The project declares the count alongside its stored name. Only the task
needs to declare the inverse that exposes `backlog`.

```rbel code bind=project-definition
(record/create 'name '~project
               'fields '((name text))
               'derived (record/create 'remaining-count remaining-count))
```

```rbel code
(export project-definition)
```

## Assigned work

Assigned work matches the coworker at the end of the `assignee` link
and the task’s `status` field.
The pack requests an index for that lookup. CWR derives identity and
relationship indexes from the type and link declarations.

```rbel code bind=assigned-work
'((keys (assignee status)))
```

## Who can read a task

A reader needs a graph grant and a matching role. A role matches when
the task’s relationship points to the authenticated coworker. A reviewer
can qualify for access without seeing the reviewer link. The first rule
controls access to the task. The remaining rules control what a reader
can see. Unlisted fields and links are private by default. Following a
link also requires permission to read its other endpoint.

For example, Pat reviews a task assigned to Sam. Pat can read its status
and see whether it is pending. Pat cannot find its project through the
task or discover the task through the project’s backlog. The same rules
apply to filters, counts and live updates.

```rbel code bind=read-policy
'((allow (manager assignee reviewer))
  (fields (((status pending?) (manager assignee reviewer))
           ((summary) (manager assignee))))
  (links ((manager (manager assignee))
          (assignee (manager assignee))
          (reviewer (manager assignee))
          (project (manager assignee)))))
```

## Create a task

Every mutation requires its own grant. CWR supplies `actor` from the
authenticated session. For creation, CWR checks whether that actor can
add a task to the supplied project. The same commit links the task to
its project, the caller as manager and the optional reviewer.
The input refs identify link targets. Only `set` writes field values.

```rbel code bind=draft
'((mode create)
  (input ((project (ref ~project))
          (summary text)
          (reviewer (optional (ref ~coworker)))))
  (allow (can-append? actor (input project) backlog))
  (set ((summary (input summary))
        (status (constant ready))))
  (link ((manager actor)
         (reviewer (input reviewer))
         (project (input project)))))
```

## Assign a task

The committed `manager` link must point to the caller. Assignment links
the task to a participant and updates its status in the same commit.
The new assignee still needs a graph grant.

```rbel code bind=assign
'((mode update)
  (input ((to (ref ~coworker))))
  (allow manager)
  (require (and (= status (constant ready))
                (participant? (input to))))
  (set ((status (constant assigned))))
  (link ((assignee (input to)))))
```

## Complete a task

Completion requires the committed `assignee` link to point to the caller.
The caller cannot write `status` directly. A rejected operation leaves
the task, indexes and subscriptions unchanged.

```rbel code bind=complete
'((mode update)
  (allow assignee)
  (require (= status (constant assigned)))
  (set ((status (constant done)))))
```

## Task definition

The planning pack imports the authored record as `planning/task`. Each
binding above supplies one part of the definition.

```rbel code bind=task
(record/create
  'name type-name
  'fields fields
  'relationships relationships
  'derived (record/create 'pending? pending?)
  'indexes (record/create 'assigned-work assigned-work)
  'read-policy read-policy
  'mutations (record/create 'draft draft 'assign assign 'complete complete))
```

```rbel code
(export task)
```

The assignment rule is available on the assembled record.

```rbel example=task-assignment
(with (mutations (record/get planning/task 'mutations)
       action (record/get mutations 'assign))
  (list (symbol? (record/get planning/task 'name))
        (record/get planning/task 'name)
        (record/get action 'allow)
        (record/get action 'set)
        (record/get action 'link)))
=> (t ~task manager ((status (constant assigned))) ((assignee (input to))))
```

## What readers see

Lee drafts “Build the release” with Pat as reviewer. Sam and Pat both
have permission to request completion. Only the assignee can complete
this task.

| Operation | Task status | Sam sees | Pat sees | In Sam’s assigned work |
| --- | --- | --- | --- | --- |
| Lee drafts the task | `ready` | No task | Status and pending flag | No |
| Lee assigns it to Sam | `assigned` | Full task | Status and pending flag | Yes |
| Pat tries to complete it | `assigned` | No change | No change | Yes |
| Sam completes it | `done` | Full task | Status and pending flag | No |

See [the reader views](#check-the-reader-views) for the results of each operation.

## Publish the task

The pack resolves `~task` in two steps. The name selects the logical
type, then the publication selects a revision of that type. The
`type_ref` takes the form `cwp://<type>`. Its `definition_ref` takes the
form `cwp://<type>@<revision>`. Both parts are UUIDv7s. The publisher
and the name live in the namespace.

The example uses fixed refs to make the changes easy to follow. The
task type ends in `01` and its first definition ends in `11`. The pack supplies
the type bindings. The [compiler](../compile-entity.rbel.md) takes
the task’s fields, links, expressions and policies from the record above.
The team provides the coworker type and CWR binds each participant to a
session.

```rbel code
(require "~cwr")
(require "~@/areas/cwp/memos/planning-ids.rbel.md")
(require "~@/areas/cwp/compile-entity.rbel.md")
```

```rbel code bind=type-pins
'((types
      ((task ((publisher planning)
              (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                    (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011)))))
       (project ((publisher planning)
                 (pin ((type_ref cwp://01940000-0000-7000-8000-000000000002)
                       (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)))))
       (coworker ((publisher team)
                  (pin ((type_ref cwp://01940000-0000-7000-8000-000000000003)
                        (definition_ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)))
                  (participant t) (fields nil)))))
    (relationships nil))
```

CWP derives each relationship’s identity from its owning type and
local name during publication. It records the assigned UUIDv7s so that
reopening the graph preserves the same refs. A new endpoint revision
requires a new relationship revision. The logical relationship stays
the same. The project link and its inverse share one pin.

The compiler requests UUIDs from the pack’s [allocation
record](planning-ids.rbel.md). The authored task supplies the complete
relationship declarations.

Combine the project’s authored fields and derived count with its pin.
The task slot stays open until compilation.

```rbel code bind=bindings
(with (types (record/get type-pins 'types)
       project (append (record/get types 'project) (record/without project-definition 'name)))
  (record/with type-pins 'types (record/with types 'project project)))
```

```rbel code bind=publication
(cwp/compile--entity task bindings (planning-ids/allocator 'initial))
```

Look up the task definition in this publication.

```rbel code bind=published-task
(record/get (record/get publication 'types) 'task)
```

```rbel code
(export published-task)
(export publication)
```

The published **definition** records both its identity and the logical
type it belongs to. The manager link and assignment input each point
directly to the same coworker definition.

```rbel example=task-publication
(with (published planning/published-task
       manager (record/get (record/get published 'relationships) 'manager)
       action (record/get (record/get published 'mutations) 'assign))
  (list (record/get planning/task 'name)
        (cwp/logical-ref published)
        (cwp/revision-ref published)
        (record/get (record/get planning/task 'relationships) 'manager)
        manager
        (= (second manager) (second (record/get (record/get action 'input) 'to)))))
=> (~task
    cwp://01940000-0000-7000-8000-000000000001
    cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011
    (one ~coworker)
    (one cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)
    t)
```

The project link points to a specific project definition. Its inverse
gets the task endpoint from the enclosing definition. The author only
supplies the name and ordering of the reverse traversal.

```rbel example=task-endpoints
(with (published planning/published-task
       links (record/get published 'relationship-publications)
       project (record/get links 'project))
  (list (map links first)
        (record/get project 'to)
        (list (record/get project 'cardinality) (record/get project 'from))
        (list 'inverse (list 'ordered-many (record/get project 'ordered-many)))))
=> ((project manager assignee reviewer)
    cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011
    (one cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)
    (inverse (ordered-many backlog)))
```

## Run the four operations

Lee, Sam and Pat each sign in separately. Everyone can read the project.
Only Lee can append to its backlog. Sam and Pat have identical grants
for completion, so the difference in their results comes from task roles.

```rbel code
(require "~@/areas/cwr/live-query.rbel.md")

(define-function create--graph ()
  (with (people (map '(lee sam pat)
                 (function (person)
                   (cwp/define--coworker
                     (record/create 'ref person 'integrations (list (list person 'local 'session))
                                    'default_integration person))))
         team (cwp/define--pack
                (record/create 'ref 'planning 'coworkers people 'entity_schema publication
                  'capabilities '(read-resource write-entities define-entities
                                  draft append-backlog assign complete)))
         setup '((ref release) (runtime_ref local)
                 (grants ((manage lee (read-resource write-entities define-entities
                                       draft append-backlog assign))
                          (work sam (read-resource write-entities complete))
                          (review pat (read-resource write-entities complete))))))
    (cwr/create--graph team 'lee setup '((local session nil)))))
(export create--graph)
```

Give the project an address and an empty backlog. For each subsequent
write, supply a fresh revision. The graph keeps the original project
identity even when Lee changes its name.

```rbel code bind=project
'(release project "01940000-0000-7000-8000-000000000032")
```

```rbel code bind=item
'(release task "01940000-0000-7000-8000-000000000031")
```

```rbel code
(export project)
(export item)
(define-function write--project (lee revision name backlog)
  (with (pin (cwp/resolve--entity-name publication 'planning '~project)
         data (record/create 'name name 'backlog backlog))
    (cwr/write--entity-revisions lee
      (list (list revision (record/get pin 'definition_ref) data '(lee sam pat))) '(manage))))
(export write--project)
```

Sam subscribes to the two keys declared in `assigned-work`. The result
needs just one column. Take its type from the published field declaration.

```rbel code bind=query
(list 'entity-query (prepend (record/get assigned-work 'keys) 'where)
  (list (cwp/revision-ref published-task)
        (get 'status (record/get published-task 'fields))))
```

```rbel code bind=filters
'((assignee sam) (status assigned))
```

Read the entire visible projection. For the table, put status and pending
first and display the linked project by its short name. Check the link
through the index in each direction, including when Pat reads the project.

```rbel code
(define-function task-view (session grants)
  (with (view (cwr/open--entity-index session grants)
         row (view 'read item)
         parent (view 'incoming item 'project)
         children (view 'outgoing project 'project))
    (unless (= children (when parent (list item))) (error 'inconsistent-backlog))
    (when row
      (with (data (record/get row 'data)
             ordered (map '(status pending? summary manager assignee reviewer)
                       (function (key) (get key data))))
        (unless (and (= (length data) (length (filter ordered (function (pair) pair))))
                     (or (not parent) (= project parent)))
          (error 'unexpected-projection))
        (append (filter ordered (function (pair) pair))
                (when parent (list (list 'project (first parent)))))))))

(define-function observe (lee sam pat decision deliveries)
  (let matches (cwr/execute--entity-query sam '(work) query filters)
    (unless (= matches (third (first deliveries))) (error 'stale-subscription))
    (list decision (record/get (cwr/read--resource lee item '(manage)) 'status)
          (task-view sam '(work)) (task-view pat '(review)) (if matches t nil))))
```

Use the same selection for Lee and Pat. A second query requests only
status. Even Lee receives no assignee key in that case.

```rbel code
(define-function select--task (session grants keys)
  (with (fields (append (record/get published-task 'fields)
                        (record/get published-task 'relationships))
         selection (prepend (map keys (function (key) (get key fields)))
                            (cwp/revision-ref published-task)))
    (cwr/execute--entity-query session grants (list 'entity-query '(id uuid) selection)
      (record/create 'id (third item)))))

(define-function check--selection (lee pat)
  (let keys '(status assignee)
    (list (select--task lee '(manage) keys)
          (select--task pat '(review) keys)
          (select--task lee '(manage) '(status)))))
(export check--selection)
(export query)
(export filters)
```

Pat can read status but cannot follow the project link or count tasks
by an assignee hidden from view. Try the same filter with Lee’s grants
to check the draft really is in the unassigned posting.

```rbel code
(define-function check--draft (lee pat)
  (with (unassigned '((assignee nil) (status ready))
         rejected (function (address)
                    (try reason (cwr/read--entity-path pat address '(review))
                         reason 'unexpected-success)))
    (list (cwr/execute--entity-query lee '(manage) query unassigned)
          (cwr/execute--entity-query pat '(review) query unassigned)
          (cwr/read--entity-path pat 'cwp://01940000-0000-7000-8000-000000000031/status '(review))
          (rejected 'cwp://01940000-0000-7000-8000-000000000031/project/name)
          (rejected 'cwp://01940000-0000-7000-8000-000000000031/summary)
          (rejected 'cwp://01940000-0000-7000-8000-000000000031/data)
          (rejected 'cwp://01940000-0000-7000-8000-000000000031/project_ref))))
```

Lee selects just the project’s derived count. Include the project name
in Pat’s selection so a missing count is distinguishable from a missing
project. The exact path uses the project revision written by the draft.

```rbel code
(define-function project-query (selection)
  (let pin (cwp/resolve--entity-name publication 'planning '~project)
    (list 'entity-query '(id uuid)
      (prepend selection (record/get pin 'definition_ref)))))

(define-function count-views (lee pat)
  (list (cwr/read--entity-path lee
          'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000042/remaining-count
          '(manage))
        (cwr/read--entity-path lee
          'cwp://01940000-0000-7000-8000-000000000032/remaining-count '(manage))
        (cwr/execute--entity-query pat '(review)
          (project-query '((name text) (remaining-count integer)))
          (record/create 'id (third project)))))
(export count-views)
```

Create the project at checkpoint 1. Drafting writes both sides of the
link at checkpoint 2. Capture each reader’s view before the next write.
Check the graph state and deliveries immediately around Pat’s request.

```rbel code
(define-function run--story (graph)
  (with (lee (cwr/open--session graph 'lee)
         sam (cwr/open--session graph 'sam)
         pat (cwr/open--session graph 'pat)
         deliveries nil counts nil)
    (write--project lee 'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000040
                    "Launch" nil)
    (with (empty-count (cwr/read--entity-path lee
                         'cwp://01940000-0000-7000-8000-000000000032/remaining-count '(manage))
           cancel (cwr/subscribe--entity-query sam '(work) query filters
                  (function (status checkpoint rows)
                    (bel/push (list status checkpoint rows) deliveries))))
      (cwr/mutate--entity lee item 'draft
        (record/create 'project project 'summary "Build the release" 'reviewer 'pat)
        '(manage)
        'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041
        'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000042)
      (with (drafted (observe lee sam pat 'accepted deliveries)
             draft-views (check--selection lee pat)
             access (check--draft lee pat)
             saved (cwr/read--entity-path lee 'cwp://01940000-0000-7000-8000-000000000031 '(manage)))
        (cwr/mutate--entity lee item 'assign '((to sam)) '(manage)
          'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000043)
        (with (assigned (observe lee sam pat 'accepted deliveries)
               assigned-views (check--selection lee pat)
               before (cwr/get--graph-state graph)
               sent deliveries
               stop (cwr/subscribe--entity-query lee '(manage)
                      (project-query '((remaining-count integer)))
                      (record/create 'id (third project))
                      (function (status checkpoint rows)
                        (bel/push (list status checkpoint rows) counts)))
               initial counts
               revision 'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000044
               forged (try reason
                        (cwr/write--entities pat (list (list item '((assignee pat)) '(pat))) '(review))
                        reason 'unexpected-success)
               denial (try reason (cwr/mutate--entity pat item 'complete nil '(review) revision)
                         reason 'unexpected-success))
          (unless (and (= forged 'permission-denied)
                       (= denial 'permission-denied)
                       (identical? before (cwr/get--graph-state graph))
                       (identical? sent deliveries)
                       (= initial '((ok 3 ((remaining-count 1)))))
                       (identical? initial counts))
            (error 'unexpected-completion))
          (let rejected (observe lee sam pat 'denied deliveries)
            (cwr/mutate--entity sam item 'complete nil '(work) revision)
            (unless (= counts '((ok 4 ((remaining-count 0))) (ok 3 ((remaining-count 1)))))
              (error 'missing-live-count))
            (stop)
            (cancel)
            (record/create 'empty-count empty-count 'counts (reverse counts)
              'project-version (record/get (cwr/read--resource-version lee project 'latest '(manage))
                                           'version_ref)
              'drafted drafted 'saved saved 'assigned assigned
              'rejected rejected 'completed (observe lee sam pat 'accepted deliveries)
              'draft-views draft-views 'assigned-views assigned-views
              'forgery forged 'access access 'events (reverse deliveries))))))))
(export run--story)
```

## Follow a task’s project

Lee opens `/project/name` on the task. The task exposes the `project`
link and the project exposes its `name` field. Each segment needs a
declaration and read permission. Pat can open `/status` as a reviewer.
Pat cannot follow `/project`. Neither reader can address internal storage
through `/data` or `/project_ref`.

The project starts as “Launch”. Lee renames it to “Release” after
Sam completes the task. The rename leaves the completed task unchanged. Revision `41`
still identifies the draft.

| Address | After the rename |
| --- | --- |
| `cwp://<task>/project/name` | “Release” |
| `cwp://<task>@<revision-41>/project/name` | “Launch” |

CWR chooses one checkpoint before following the first link. A current
read uses the graph snapshot at the start of the read. A pinned read
uses the commit that wrote the selected task revision. Every hop uses
that checkpoint, including the project lookup. The revision UUID
identifies a write. CWR looks up its commit in the graph log.

Lee renames the project while retaining its backlog. Follow both paths
from the same session after the rename.

```rbel code
(define-function rename--project (lee)
  (write--project lee 'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000045
                  "Release" '(cwp://01940000-0000-7000-8000-000000000031)))

(define-function project-names (lee)
  (list (cwr/read--entity-path lee
          'cwp://01940000-0000-7000-8000-000000000031/project/name '(manage))
        (cwr/read--entity-path lee
          'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041/project/name
          '(manage))))
(export project-names)
```

A historical read must pass both historical and current access checks
at each step. Revoking Lee’s project access also closes the old path.
If the revision belongs to another task or its checkpoint is unavailable,
the read fails. It must never retry against current data.

## Publish another revision

The pack adds an estimate field. It keeps the binding for `~task`.
The publisher supplies the definition it expects to replace. CWP
rejects the update if another author has already moved the type to a
different revision.

Extend the original record, then compile it against the previous
publication. CWR receives the old definition as a precondition.

```rbel code bind=upgrade
(with (types (record/get bindings 'types)
       slot (record/get types 'task)
       pin (record/with (record/get slot 'pin) 'definition_ref
             'cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000021)
       replaces (record/create 'task (cwp/revision-ref published-task))
       next (record/with bindings 'replaces replaces
               'types (record/with types 'task (record/with slot 'pin pin)))
       expanded (record/with task 'fields (record/with fields 'estimate '(optional text))))
  (record/with
    (cwp/compile--entity expanded next (planning-ids/allocator 'expanded) publication)
    'replaces replaces))
```

After registering the change, read both paths and the updated schema.

```rbel code
(define-function schema-of (graph)
  (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph))))

(define-function run--example (graph)
  (with (steps (run--story graph) lee (cwr/open--session graph 'lee))
    (rename--project lee)
    (cwr/define--entities lee upgrade '(manage))
    (record/with steps 'names (project-names lee)
      'count-views (count-views lee (cwr/open--session graph 'pat)) 'later (schema-of graph))))
(export run--example)
(export schema-of)
```

The examples share one run. Loading this module alone leaves the graph
unopened so the [log host](task-replay.rbel.md) can supply its own.

```rbel code
(set observations nil)
(define-function result (key)
  (unless observations (set observations (run--example (create--graph))))
  (record/get observations key))
(export result)
```

## Check the reader views

Each result shows the decision, committed status, Sam’s view, Pat’s
view and whether Sam’s subscription contains the task. The [four
operations](#run-the-four-operations) share a graph.

### Lee drafts the task

Pat can see that the task is ready and pending. Sam has no role on the
task yet, so Sam’s view is empty.

```rbel example=task-drafted
(planning/result 'drafted)
=> (accepted ready
    nil
    ((status ready) (pending? t))
    nil)
```

Lee and Pat both read the draft. Lee can see the assignee link, so
the unassigned task includes `(assignee nil)`. Pat can see the status
but has no access to the assignee link. The lookup returns its default
`missing` only when the key is absent.

```rbel example=task-assignee-presence
(let (lee pat status-only) (planning/result 'draft-views)
  (list (record/get lee 'status) (record/get lee 'assignee 'missing)
        (record/get pat 'status) (record/get pat 'assignee 'missing)))
=> (ready nil ready missing)
```

Only Lee’s filter returns a row. Pat can open the status path.
The last two addresses name undeclared storage paths.

```rbel example=task-private-paths
(planning/result 'access)
=> ((((status ready))) nil ready resource-unavailable resource-unavailable
    unknown-entity-path unknown-entity-path)
```

### Lee assigns it to Sam

Assignment gives Sam access to the summary and project. Pat still sees
only the status and pending flag.

```rbel example=task-assigned
(planning/result 'assigned)
=> (accepted assigned
    ((status assigned) (pending? t) (summary "Build the release")
     (manager lee) (assignee sam) (reviewer pat) (project release))
    ((status assigned) (pending? t))
    t)
```

The same selection now gives Lee a populated assignee. The status-only
query still omits that field.

```rbel example=task-selected-fields
(list (planning/result 'draft-views) (planning/result 'assigned-views))
=> ((((status ready) (assignee nil)) ((status ready)) ((status ready)))
    (((status assigned) (assignee sam)) ((status assigned)) ((status assigned))))
```

### Pat tries to complete it

Pat has the completion grant, but the task names Sam as assignee.
Compare the status, both projections and subscription membership before
and after Pat’s attempt.

```rbel example=task-rejected
(list (= (rest (planning/result 'assigned)) (rest (planning/result 'rejected)))
      (planning/result 'rejected))
=> (t (denied assigned
    ((status assigned) (pending? t) (summary "Build the release")
     (manager lee) (assignee sam) (reviewer pat) (project release))
    ((status assigned) (pending? t))
    t))
```

Pat tries to supply `assignee` as scalar data before requesting completion.
CWR rejects that write. The committed link still points to Sam.

```rbel example=task-role-source
(list (planning/result 'forgery) (first (planning/result 'rejected)))
=> (permission-denied denied)
```

### Sam completes it

Sam can open the completed task because the `assignee` link still points
to Sam. The assigned-work filter drops it when the status changes to `done`.

```rbel example=task-completed
(planning/result 'completed)
=> (accepted done
    ((status done) (pending? nil) (summary "Build the release")
     (manager lee) (assignee sam) (reviewer pat) (project release))
    ((status done) (pending? nil))
    nil)
```

### The project’s remaining work

Lee subscribes to `remaining-count` after assigning the only task.
The initial result is one. Pat’s denied request produces no update.
Sam’s completion changes the count to zero without a project write.

The project selects the task’s derived predicate through the backlog.
Both expressions belong to their respective entity definitions.

```rbel example=task-derived-dependencies
(with (task (record/get planning/task 'derived)
       project (record/get planning/project-definition 'derived))
  (list (record/get (record/get task 'pending?) 'value)
        (record/get (record/get project 'remaining-count) 'value)))
=> ((!= status (constant done)) (count (filter backlog pending?)))
```

Read the deliveries captured by Lee’s original subscription. CWR
published the task completion at checkpoint 4. The project’s last
write is still the draft at checkpoint 2.

```rbel example=task-live-remaining-count
(list (planning/result 'empty-count) (planning/result 'counts)
      (planning/result 'project-version))
=> (0 ((ok 3 ((remaining-count 1))) (ok 4 ((remaining-count 0)))) 2)
```

After the rename and publication, Lee still sees one pending task at the
draft checkpoint and none today. Pat can open the project but cannot
see the task through the backlog, so the count is absent.

```rbel example=task-count-history
(planning/result 'count-views)
=> (1 0 ((name "Release")))
```

Only assignment and completion change the initial empty result.

```rbel example=task-deliveries
(planning/result 'events)
=> ((ok 1 nil) (ok 3 (((status assigned)))) (ok 4 nil))
```
## Save a task

Read the revision CWR returned at draft time. The task’s own address
ends in `31` and its revision ends in `41`. Its definition points to
the type ending in `01` at revision `11`. Both rows changed together.

```rbel example=task-instance
(let saved (planning/result 'saved)
  (list (record/get saved 'revision_ref) (record/get saved 'definition_ref)
        (record/get saved 'checkpoint_ref) (record/get (record/get saved 'data) 'status)))
=> (cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041
    cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011
    2 ready)
```

Compare the current path with the task’s first revision.

```rbel example=task-project-name
(planning/result 'names)
=> ("Release" "Launch")
```

A fresh lookup sees the estimate. The saved task still points to the
original fields. Both definitions belong to the same logical type.

```rbel example=task-revision
(with (saved (planning/result 'saved)
       later (planning/result 'later)
       current (cwp/resolve--entity-name later 'planning '~task)
       definitions (record/get later 'definitions)
       before (record/get definitions (record/get saved 'definition_ref))
       after (record/get definitions (record/get current 'definition_ref)))
  (list (record/get (record/get before 'pin) 'type_ref)
        (= (record/get (record/get before 'pin) 'type_ref)
           (record/get (record/get after 'pin) 'type_ref))
        (record/get saved 'definition_ref)
        (record/get current 'definition_ref)
        (map (record/get before 'fields) first)
        (map (record/get after 'fields) first)))
=> (cwp://01940000-0000-7000-8000-000000000001
      t
      cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011
      cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000021
      (summary status)
      (summary status estimate))
```


Each relationship keeps its identity. Changing the task endpoint gives
all four relationships fresh revisions. Resolve the old pins through
the graph’s current schema.

```rbel example=task-relationship-revisions
(with (schema (planning/result 'later)
       current (record/get (record/get schema 'types) 'task))
  (map '(project manager assignee reviewer)
    (function (name)
      (with (old (cwp/relationship-pin planning/published-task name)
             next (cwp/relationship-pin current name)
             id (record/get old 'definition_ref))
        (and id (= (record/get old 'type_ref) (record/get next 'type_ref))
             (!= id (record/get next 'definition_ref))
             (= (cwp/pinned-relationship schema id)
                (cwp/published-relationship planning/published-task name)))))))
=> (t t t t)
```
