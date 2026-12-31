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
