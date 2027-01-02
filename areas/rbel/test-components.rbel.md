# Component expressions

Run these checks from the repository root.

```sh
coworkers/bin/rbel test component-syntax component-evaluation component-scope component-state-declarations component-local-definition component-task-row
```

Quoting a tag shows the call before evaluation. Pack exports, local references
and parameters all participate in lookup. Comparisons, strings and comments keep
their usual meanings.

```rbel example=component-syntax
(let ui/Box 'local-box (render/tree <ui/Box />))
=> (local-box nil nil)

(let ~bfds/Inline (function (options) "Replacement")
  (render/tree <~bfds/Inline />))
=> "Replacement"

'<~bfds/Inline options><~task-row task/><row task/>status</~bfds/Inline>
=> (render ~bfds/Inline options (render ~task-row task) (render row task) status)

(do
  (bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
  (require "~bfds"))
=> nil

(with (options '((gap md)) ~task-row '~task-row)
  (render/tree
    <~bfds/Inline options>
      ; </ignored>
      (when (< 1 2) <~task-row />)
      (list (<= 1 1) (> 2 1) (>= 2 2) (!= '~task '~planning/task))
      "</literal>"
    </~bfds/Inline>))
=> (bfds/Inline ((gap md)) ((~task-row nil nil) (t t t t) "</literal>"))

(let ui/Box 'ui/Box (render/tree <ui/Box>'ready</ui/Box>))
=> (ui/Box nil (ready))

(symbol-to-text (bel/read (list "<Badge/>")))
=> "<Badge/>"
```

The configuration and children run in source order when the tree is
requested. A non-record fails then. A skipped branch never runs.

```rbel example=component-evaluation
(with (ui/Box 'ui/Box seen nil)
  (let box <ui/Box (do (set seen '(config)) (record/create 'gap 'md))>
             (do (set seen (prepend seen 'child)) 'ready)
             (when nil <ui/Box 42>(error 'unexpected)</ui/Box>)
           </ui/Box>
    (list seen (render/tree box) seen)))
=> (nil (ui/Box ((gap md)) (ready nil)) (child config))

(let ui/Box 'ui/Box (safe (render/tree <ui/Box '((gap md) (gap sm)) />)))
=> nil

(let ui/Box 'ui/Box (safe (render/tree <ui/Box 42 />)))
=> nil
```

A closure captures the component and the task. A caller can shadow
the row without changing an existing renderable or that closure.

```rbel example=component-scope
(with (task '((summary "Ship"))
       ~task-row (function (input) (record/get input 'summary))
       row ~task-row
       saved <row task />
       make (function () <row task />))
  (let row (function (input) "Compact")
    (map (list saved (make) <row task /> (render row task)
               <~task-row task /> (render ~task-row task)) render/tree)))
=> ("Ship" "Ship" "Compact" "Compact" "Ship" "Ship")
```

Run the [task component kitchen sink](../cwp/memos/task-components.rbel.md)
including the full row, both list variants and the layout examples.

```rbel example=component-task-row
(bel/load "~@/areas/cwp/memos/task-components.rbel.md")
=> nil

(bel/load "~@/areas/cwp/memos/task-component-acceptance.rbel.md")
=> nil
```

## Check declaration boundaries

Validate declarations at expansion, even in branches that would never
run. A quoted list containing the symbol `state` is ordinary data.
A state initializer runs once per mount and may only store a boolean.

```rbel example=component-state-declarations
(try problem (define-component ~nested ()
               (if nil (state flag nil) t))
     problem 'accepted)
=> nested-component-state

(try problem (define-component ~nested-unquote ()
               <ui/Box `((label ,(state flag nil))) />)
     problem 'accepted)
=> nested-component-state

(try problem (define-component ~untyped ((task)) task)
     problem 'accepted)
=> invalid-component-input

(try problem (define-component ~late ()
               "Body" (state flag nil))
     problem 'accepted)
=> late-component-state

(try problem (define-component ~duplicate ()
               (state flag nil) (state flag t) flag)
     problem 'accepted)
=> duplicate-component-binding

(try problem (define-component ~collision ((flag boolean))
               (state flag nil) flag)
     problem 'accepted)
=> duplicate-component-binding

(do
  (define-component ~invalid () (state cache '((query result))) cache)
  (try problem (component/mount nil 'test ~invalid nil) problem 'accepted))
=> expected-boolean-state

(do
  (set calls nil)
  (define-component ~counter ()
    (state enabled (do (set calls (prepend calls 'init)) t))
    (if enabled '(state data)))
  (with (instances (component/mount nil 'test ~counter nil)
         counter (component/bind instances 'test ~counter))
    (list (render/tree <counter />) (render/tree <counter />) calls
          (safe (component/mount instances 'test ~counter nil)))))
=> ((state data) (state data) (init) nil)
```

A field named `state` in a quasiquoted record is data. Its unquoted
value comes from the input. A file can export a component under its
own namespace without publishing a bare name.

```rbel example=component-local-definition
(do
  (bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
  (require "~bfds"))
=> nil

(do
  (define-component ~label ((title text))
    <~bfds/Text `((state ,title)) />)
  (render/tree <~label '((title "Ready")) />))
=> (bfds/Text ((state "Ready")) nil)

(require "~@/areas/cwp/memos/task-components.rbel.md")
=> nil

(list (function? task-components/~disclosure) (safe ~disclosure))
=> (t nil)
```
