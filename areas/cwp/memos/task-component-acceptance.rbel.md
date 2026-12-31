# Task component acceptance checks

The [task components](task-components.rbel.md) render supplied projections.
These records exercise presentation with a pending completion, an empty
assignee link and a hidden link. The compiler needs none of these rows.

```rbel code
(namespace task-checks)
(require "task-components.rbel.md")
(set writes nil)
(define-function dispatch (intent) (set writes (prepend writes (second intent))))
(set project
  '((name "Release")
    (backlog (((summary "Ship") (status assigned) (assignee ((name "Sam")))
               (available (complete)) (pending (complete)))
              ((summary "Review") (status draft) (assignee nil)
               (available (assign)))))
    (completed (((summary "Build") (status done))))))
(define-function contents (row) (third (first (third row))))
(set backlog (record/get project 'backlog))
(set task (first backlog))
```

```rbel code
(set ~task-row task-components/~task-row)
(set ~compact-task-row task-components/~compact-task-row)
(set ~task-list task-components/~task-list)
```

Check the entire first row. Removing the assignee field hides the
subtitle. Removing available actions hides both buttons. An idle
completion has neither a disabled state nor a spinner.

```rbel example=standard-row
(render/tree <~task-row `((task ,task)) />)
=> (bfds/ListItem nil
     ((bfds/Inline ((align center) (justify between) (gap md))
       ((bfds/TextStack ((title "Ship") (subtitle "Sam")) nil)
        (bfds/Badge ((size small) (variant secondary)) (assigned))
        (bfds/Inline ((gap sm))
          (nil (bfds/Button ((variant primary) (size small) (disabled t)
                             (spinner t) (onClick (invoke complete))) ("Complete"))))))))

(let items (contents (render/tree <~task-row `((task ,(second backlog))) />))
  (list (second (first items)) (third (third items))))
=> (((title "Review") (subtitle "Unassigned"))
    ((bfds/Button ((variant secondary) (size small) (onClick (invoke assign))) ("Assign")) nil))

(let items (contents (render/tree <~task-row `((task ,nil)) />))
  (list (second (first items)) (third (third items))))
=> (((title nil) (subtitle nil)) (nil nil))

(let items (contents (render/tree <~task-row `((task ,(record/without task 'pending))) />))
  (second (second (third (third items)))))
=> ((variant primary) (size small) (disabled nil) (spinner nil) (onClick (invoke complete)))
```

Use the same ordered backlog twice. Compare every standard row to
its direct call and the complete compact tree to literal data. Extra
fields, action descriptors or controls would fail the latter check.
The task and the write log must remain unchanged.

```rbel example=caller-supplied-rows
(with (standard (render/tree <~task-list `((tasks ,backlog) (row ,~task-row)) />)
       compact (render/tree <~task-list `((tasks ,backlog) (row ,~compact-task-row)) />))
  (list (= standard
           (list 'bfds/List nil
             (list (map backlog (function (item) (render/tree <~task-row `((task ,item)) />))))))
        (!= standard compact) compact writes task))
=> (t t
    (bfds/List nil
      (((bfds/ListItem nil ("Ship" (bfds/Badge nil (assigned))))
        (bfds/ListItem nil ("Review" (bfds/Badge nil (draft)))))))
    nil ((summary "Ship") (status assigned) (assignee ((name "Sam")))
         (available (complete)) (pending (complete))))
```

## Page layout and actions

```rbel code
(set page task-components/page)
```

Check the page order, both headings and the lists beneath them. Each
list must match a direct call with the intended row.

```rbel example=page-layout
(with (parts (third (render/tree (page project)))
       sections (third (first (third parts)))
       open (third (first sections))
       done (third (second sections)))
  (list (first parts) (second parts) (last parts)
        (first open) (first done)
        (= (first (second open))
           (render/tree <~task-list `((tasks ,backlog) (row ,~task-row)) />))
        (= (first (second done))
           (render/tree <~task-list `((tasks ,(record/get project 'completed))
                                     (row ,~compact-task-row)) />))
        writes))
=> ("Release" "Tasks" "End"
    (bfds/TextStack ((title "Backlog") (subtitle "Open work")) nil)
    (bfds/TextStack ((title "Completed") (subtitle nil)) nil)
    t t nil)
```

Finally, simulate one explicit click after rendering. No mutation
occurred before dispatch.

```rbel example=explicit-click
(let items (contents (render/tree <~task-row `((task ,(record/without task 'pending))) />))
  (let button (second (third (third items)))
    (list writes (dispatch (record/get (second button) 'onClick)))))
=> (nil (complete))
```

## Independent disclosures

```rbel code
(set ~disclosure task-components/~disclosure)
(set mount-page task-components/mount-page)
(set update-page task-components/update-page)
(set disclosure-page task-components/disclosure-page)
(set button-event task-components/button-event)
(set backlog-options task-components/backlog-options)
(set completed-options task-components/completed-options)
```

Read the event from each actual button. Open completed work and then
close the backlog. Repeating a render retains the same state. The
original snapshot still shows only the backlog. Neither task records
nor rendered lists appear in the state.

```rbel code
(define-function visible-sections (stacks)
  (map stacks (function (stack) (if (second (third stack)) t nil))))
```

```rbel example=disclosure-events
(with (initial (mount-page)
       before (third (render/tree (disclosure-page initial project)))
       show (button-event (second before))
       both (update-page initial show)
       opened (third (render/tree (disclosure-page both project)))
       hide (button-event (first opened))
       after (update-page both hide))
  (list initial show hide after (visible-sections before) (visible-sections opened)
        (visible-sections (third (render/tree (disclosure-page after project))))
        (= opened (third (render/tree (disclosure-page both project))))))
=> (((backlog ((expanded t))) (completed ((expanded nil))))
    (toggle completed expanded) (toggle backlog expanded)
    ((backlog ((expanded nil))) (completed ((expanded t))))
    (t nil) (t t) (nil t) t)
```

## Release a mounted instance

Changing the initial input on rerender cannot reinitialize a mounted
instance. A closed disclosure must ignore even a failing child.
Unmount removes the entry. An event for the absent entry is rejected.
Remounting starts from the new initial input.

```rbel example=disclosure-remount
(with (initial (component/mount nil 'one ~disclosure completed-options)
       closed (component/bind initial 'one ~disclosure)
       released (component/unmount initial 'one)
       fresh (component/mount released 'one ~disclosure backlog-options)
       opened (component/bind fresh 'one ~disclosure))
  (list (render/tree <closed backlog-options>(error 'unused-child)</closed>)
        released (safe (component/dispatch released '(toggle one expanded)))
        (render/tree <opened completed-options>"Visible"</opened>)))
=> ((bfds/Stack ((gap sm))
      ((bfds/Button ((variant ghost) (onClick (toggle one expanded))) ("Backlog")) nil))
    nil nil
    (bfds/Stack ((gap sm))
      ((bfds/Button ((variant ghost) (onClick (toggle one expanded))) ("Completed"))
       ("Visible"))))
```
