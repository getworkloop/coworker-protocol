# Task component kitchen sink

Render the [task view](task-views.rbel.md) as RBel data. Two callers
share a list and choose different rows. A layout can also decide which
children to visit. Run the [acceptance checks](task-component-acceptance.rbel.md) from the repository root.

```sh
coworkers/bin/rbel test component-task-row
```

## Read a tag

The task view requires the [BFDS pack](../../../resources/packs/bfds/pack.rbel.md).
The installation supplies the document for its resource ID. The pack
exports `List` under `~bfds`. The browser renders it with React.

```rbel code
(namespace task-components)
(bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
(require "~bfds")
```

Every tag looks up a name. Here `~bfds/List` comes from the pack,
`~task-row` comes from this document and the caller supplies `row`.
Quoting the expression shows the calls before any lookup runs.

```rbel example=component-calls
'<~bfds/List><~task-row inputs /><row inputs /></~bfds/List>
=> (render ~bfds/List nil (render ~task-row inputs) (render row inputs))
```

The [render macro](../../rbel/rbel.rbel.md#render-a-component) captures
the call in a zero-argument function. Each child expression has its own
function in the author's scope. `render/tree` runs the selected calls
and returns data. A browser node contains its name, configuration and
ordered children. A map contributes one list of children. A false
condition contributes `nil`. Treat child lists as immutable.

## Render a standard row

The row takes one `~task`. i2 follows the reads in the body and its
helpers. The input type identifies the entity whose fields i2 checks.
The available actions come from the authorized projection. Pending
actions belong to the current interaction.

An empty assignee link displays “Unassigned”. An omitted link leaves
the subtitle hidden. A button describes an intent for later dispatch.

```rbel code
(define-function when-empty (person fallback)
  (if (= person 'hidden) nil
      person (record/get person 'name)
      fallback))

(define-function invoke (action) (list 'invoke action))
```

The badge has a fixed configuration, so quote it. The text and buttons
mix fixed names with computed values, so use quasiquote and unquote
just the values that change.

```rbel code
(define-component ~task-row ((task ~task))
  (with (summary (record/get task 'summary)
         assignee (record/get task 'assignee 'hidden)
         status (record/get task 'status)
         available? (function (action) (contains? (record/get task 'available) action))
         pending? (function (action) (contains? (record/get task 'pending) action)))
    <~bfds/ListItem>
      <~bfds/Inline '((align center) (justify between) (gap md))>
        <~bfds/TextStack
          `((title ,summary)
            (subtitle ,(when-empty assignee "Unassigned"))) />
        <~bfds/Badge '((size small) (variant secondary))>
          status
        </~bfds/Badge>
        <~bfds/Inline '((gap sm))>
          (when (available? 'assign)
            <~bfds/Button `((variant secondary) (size small)
                           (onClick ,(invoke 'assign)))>
              "Assign"
            </~bfds/Button>)
          (when (available? 'complete)
            <~bfds/Button `((variant primary) (size small)
                           (disabled ,(pending? 'complete))
                           (spinner ,(pending? 'complete))
                           (onClick ,(invoke 'complete)))>
              "Complete"
            </~bfds/Button>)
        </~bfds/Inline>
      </~bfds/Inline>
    </~bfds/ListItem>))
(export ~task-row)
```

## Supply a row to one list

The compact row reads summary and status. Passing the row function
lets i2 follow the selected body at each call site. The comma in
`(row ,~compact-task-row)` passes the function itself.

```rbel code
(define-component ~compact-task-row ((task ~task))
  <~bfds/ListItem>
    (record/get task 'summary)
    <~bfds/Badge>(record/get task 'status)</~bfds/Badge>
  </~bfds/ListItem>)
(export ~compact-task-row)

(define-component ~task-list
  ((tasks (many ~task)) (row (component ~task)))
  <~bfds/List>
    (map tasks (function (task) <row `((task ,task)) />))
  </~bfds/List>)
(export ~task-list)
```

## Forward and wrap children

A section forwards its body after the heading. A card list wraps each
child separately, preserving order. The optional description defaults
to `nil`. Returning children in a list preserves their grouping.

```rbel code
(define-component ~section
  ((title text) (description (optional text)) (children (many renderable)))
  <~bfds/Stack>
    <~bfds/TextStack `((title ,title)
                      (subtitle ,description)) />
    children
  </~bfds/Stack>)
(export ~section)

(define-component ~card-list ((children (many renderable)))
  <~bfds/Stack>
    (map children (function (child) <~bfds/Card>child</~bfds/Card>))
  </~bfds/Stack>)
(export ~card-list)
```

The two cards retain text and a nested component respectively.

```rbel example=wrapped-children
(render/tree <~card-list>"First" <~bfds/Badge>"Second"</~bfds/Badge></~card-list>)
=> (bfds/Stack nil (((bfds/Card nil ("First"))
                     (bfds/Card nil ((bfds/Badge nil ("Second")))))))
```

## Compose a page

The overview uses standard rows for open work and compact rows for
completed work. The page receives named renderables in a normal record
and its body as positional children. Each unquoted tag builds a delayed
value. An ordinary unquoted function call still runs when the record
is built.

```rbel code
(define-component ~project-overview ((project ~project))
  <~bfds/Stack>
    <~section '((title "Backlog") (description "Open work"))>
      <~task-list `((tasks ,(record/get project 'backlog)) (row ,~task-row)) />
    </~section>
    <~section '((title "Completed"))>
      <~task-list `((tasks ,(record/get project 'completed)) (row ,~compact-task-row)) />
    </~section>
  </~bfds/Stack>)
(export ~project-overview)

(define-component ~project-header ((project ~project)) (record/get project 'name))
(define-component ~project-navigation () "Tasks")
(define-component ~project-footer () "End")

(define-component ~page
  ((header renderable) (sidebar (optional renderable))
   (footer renderable) (children (many renderable)))
  <~bfds/Page>
    header
    sidebar
    children
    footer
  </~bfds/Page>)
(export ~page)

(define-function page (project)
  <~page `((header ,<~project-header `((project ,project)) />)
           (sidebar ,<~project-navigation />)
           (footer ,<~project-footer />))>
    <~project-overview `((project ,project)) />
  </~page>)
(export page)
```

## Ignore and reorder children

This layout chooses the second child before the first and ignores the
third and the sidebar. Even the sidebar's input would fail if evaluated.
The selected expressions retain the author’s binding across shadowing.
These checks establish local evaluation behavior. Avoiding data fetches
requires separate i2 and CWR planning and execution tests.

```rbel code
(define-component ~preview
  ((header renderable) (sidebar (optional renderable)) (children (many renderable)))
  <~bfds/Stack>
    (second children)
    header
    (first children)
  </~bfds/Stack>)
(export ~preview)
```

```rbel example=select-children
(let label "Outer"
  (let preview
       <~preview `((header ,<~bfds/Text>label</~bfds/Text>)
                   (sidebar ,<~project-navigation (error 'unused-input) />))>
         "First"
         label
         (error 'unused-child)
       </~preview>
    (let label "Inner" (render/tree preview))))
=> (bfds/Stack nil ("Outer" (bfds/Text nil ("Outer")) "First"))
```

## Mount two disclosures

A disclosure owns one local boolean. Its button describes a toggle
event addressed to that instance. Rendering never dispatches the event.
The [component library](../../rbel/component.rbel.md) binds inputs by
name. The boolean state is checked at mount.

```rbel code
(define-component ~disclosure
  ((title text) (initially-open (optional boolean)) (children (many renderable)))
  (state expanded (or initially-open nil))
  <~bfds/Stack '((gap sm))>
    <~bfds/Button `((variant ghost) (onClick ,(toggle 'expanded)))>
      title
    </~bfds/Button>
    (when expanded children)
  </~bfds/Stack>)
(export ~disclosure)
```

Mount once for each section. Keep the resulting record in the host
and pass it back on each render. Both sections share the declaration.
The backlog starts open and completed work starts closed. Each task
collection is read inside its delayed child, so a closed disclosure
can skip the lookup.

```rbel code
(set backlog-options '((title "Backlog") (initially-open t)))
(set completed-options '((title "Completed")))

(define-function mount-page ()
  (component/mount
    (component/mount nil 'backlog ~disclosure backlog-options)
    'completed ~disclosure completed-options))
(export backlog-options)
(export completed-options)
(export mount-page)

(define-function update-page (instances event)
  (component/dispatch instances event))
(export update-page)

(define-function disclosure-page (instances project)
  (with (open-work (component/bind instances 'backlog ~disclosure)
         finished-work (component/bind instances 'completed ~disclosure))
    <~bfds/Stack>
      <open-work backlog-options>
        <~task-list `((tasks ,(record/get project 'backlog)) (row ,~task-row)) />
      </open-work>
      <finished-work completed-options>
        <~task-list `((tasks ,(record/get project 'completed)) (row ,~compact-task-row)) />
      </finished-work>
    </~bfds/Stack>))
(export disclosure-page)
```

Read the event from the actual button.

```rbel code
(define-function button-event (stack)
  (record/get (second (first (third stack))) 'onClick))
(export button-event)
```

## Release a mounted instance

Changing the initial input on rerender cannot reinitialize a mounted
instance. A closed disclosure must ignore even a failing child.
Unmount removes the entry. An event for the absent entry is rejected.
Remounting starts from the new initial input.

The local checks concern state and evaluation. Releasing an actual
query also requires the host to reconcile demand after dispatch and
unmount. A closed disclosure alone cannot prove a subscription ended.

## Follow a project through reordering

Three project records carry CWP revision addresses. The host supplies
a parent and a stable declaration site, `project-row`. The
[instance mapper](../component-instances.rbel.md) derives identity from
the source entity before projecting its title and children. Changing
the name, revision or position does not change the instance key.

```rbel code
(require "~@/areas/cwp/component-instances.rbel.md")
```

An optional navigation entry scopes the parent. Reconciliation happens
before rendering and drops departed keys. The map carries the binding
for each instance into its closure. Only an expanded child asks for
the corresponding backlog.

```rbel code
(define-function project-parent (entry)
  (if entry (list entry 'projects) 'projects))

(define-function project-key (item (optional entry))
  (component/instance-key (project-parent entry) 'project-row item))
(export project-key)

(define-function project-options (item)
  `((title ,(record/get item 'name))))

(define-function reconcile-projects (instances items (optional entry))
  (component/reconcile instances (project-parent entry) 'project-row
                       items ~disclosure project-options))
(export project-options)
(export reconcile-projects)

(define-function project-list (instances items (optional entry))
  <~bfds/Stack>
    (component/map-instances instances (project-parent entry) 'project-row
      items ~disclosure
      (function (disclosure item)
        <disclosure (project-options item)>
          <~task-list `((tasks ,(record/get item 'backlog)) (row ,~task-row)) />
        </disclosure>))
  </~bfds/Stack>)
(export project-list)

```

## Separate identity from invalidation

Moving rows preserves their dependencies. A new revision invalidates
only the affected project. Changes to authorization or local inputs
also invalidate that project. The host must reauthorize actual reads.

## Navigate Back and Forward

The [history](../navigation.rbel.md) keeps each visit’s local state
separate. A fresh visit gets a fresh entry, even for the same route.
The active entry scopes the parent of every disclosure. The host
must release the departing entry’s subscriptions and supply current,
authorized data before rendering the destination. This example
simulates those inputs in RBel. It does not drive a browser.

```rbel code
(require "~@/areas/cwp/navigation.rbel.md")

(define-function activate-projects (history items)
  (navigation/save history
    (reconcile-projects (navigation/instances history) items (navigation/entry history))))
(export activate-projects)

(define-function projects-page (history items)
  (project-list (navigation/instances history) items (navigation/entry history)))
(export projects-page)
```

The detail route in this example identifies a single task. Its local
disclosure controls whether to show the current summary. Activation
creates an instance only on the first visit. Missing authorization
supplies no task and produces no detail view.

```rbel code
(define-function detail-key (history)
  (list (list (navigation/entry history) 'detail) 'task-info (navigation/route history)))

(define-function activate-detail (history)
  (with (instances (navigation/instances history) key (detail-key history))
    (if (get key instances) history
        (navigation/save history (component/mount instances key ~disclosure nil)))))
(export activate-detail)

(define-function detail-page (history task)
  (when task
    (let disclosure (component/bind (navigation/instances history) (detail-key history) ~disclosure)
      <disclosure '((title "Task"))>
        (record/get task 'summary)
      </disclosure>)))
(export detail-page)
```

## Discard a forward path

Going Back and pushing Projects again replaces the forward path.
The new visit cannot receive events from the original visit. Its
disclosures start closed. The previous visit retains its own open disclosures.
A two-entry limit evicts the oldest visit after the next two pushes.
