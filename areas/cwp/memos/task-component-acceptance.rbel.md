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

## Reordering and replacement

```rbel code
(set reconcile-projects task-components/reconcile-projects)
(set project-list task-components/project-list)
(set project-key task-components/project-key)
(set project-options task-components/project-options)
```

```rbel code
(set projects
  '(((revision_ref cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000132)
     (name "Acme") (backlog (((summary "Ship") (status assigned)))))
    ((revision_ref cwp://01940000-0000-7000-8000-000000000033@01940000-0000-7000-8000-000000000133)
     (name "Globex") (backlog (((summary "Review") (status draft)))))
    ((revision_ref cwp://01940000-0000-7000-8000-000000000034@01940000-0000-7000-8000-000000000134)
     (name "Initech") (backlog nil))))
(export projects)

(set reordered (list (third projects) (first projects) (second projects)))
(set renamed
  (list (first reordered)
        (record/with (second reordered) 'name "Acme Labs"
          'revision_ref 'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000232)
        (third reordered)))
(set replaced
  (list (first reordered)
        '((revision_ref cwp://01940000-0000-7000-8000-000000000035@01940000-0000-7000-8000-000000000135)
          (name "Umbrella") (backlog nil))
        (third reordered)))
(export reordered)
(export renamed)
(export replaced)

(define-function project-stacks (instances items)
  (first (third (render/tree (project-list instances items)))))

(define-function project-labels (stacks)
  (map stacks (function (stack) (first (third (first (third stack)))))))
```

Click the first disclosure. Acme alone stays open through a move and
a rename. Its button still targets the original entity. The replacement
starts closed and cannot receive the departed instance’s event.

```rbel example=stable-project-disclosure
(with (initial (reconcile-projects nil projects)
       event (button-event (first (project-stacks initial projects)))
       expanded (update-page initial event)
       moved (reconcile-projects expanded reordered)
       revised (reconcile-projects moved renamed)
       fresh (reconcile-projects revised replaced)
       moved-rows (project-stacks moved reordered)
       revised-rows (project-stacks revised renamed))
  (list (visible-sections (project-stacks expanded projects))
        (project-labels moved-rows) (visible-sections moved-rows)
        (project-labels revised-rows) (visible-sections revised-rows)
        (= event (button-event (second revised-rows)))
        (visible-sections (project-stacks fresh replaced))
        (safe (update-page fresh event))))
=> ((t nil nil) ("Initech" "Acme" "Globex") (nil t nil)
    ("Initech" "Acme Labs" "Globex") (nil t nil) t (nil nil nil) nil)
```

## Separate identity from invalidation

Moving rows preserves their dependencies. A new revision invalidates
only the affected project. Changes to authorization or local inputs
also invalidate that project. The host must reauthorize actual reads.

```rbel example=project-dependencies
(with (acme (project-key (first projects))
       auth (function (item) 'allowed)
       local (function (key item) 'small)
       tokens (function (items grant size)
                (component/dependencies 'projects 'project-row items grant size))
       original (tokens projects auth local)
       changed (function (next) (component/invalidated original next)))
  (list (changed (tokens reordered auth local))
        (= (list acme) (changed (tokens renamed auth local)))
        (= (list acme)
           (changed (tokens projects
                      (function (item) (if (= acme (project-key item)) 'denied 'allowed))
                      local)))
        (= (list acme)
           (changed (tokens projects auth
                      (function (key item) (if (= acme key) 'large 'small)))))))
=> (nil t t t)
```

The same project can appear in another declaration or parent with
independent state. Within one site, reject duplicate identities unless
the caller supplies stable distinguishing keys. A title alone cannot
identify a stateful item.

```rbel example=project-key-boundaries
(with (item (first projects)
       one (list item)
       at (function (instances parent site)
            (component/reconcile instances parent site one ~disclosure project-options))
       start (at (at (at nil 'projects 'project-row) 'projects 'aside) 'other 'project-row)
       opened (update-page start (list 'toggle (project-key item) 'expanded))
       state-of (function (parent site)
                   (record/get (record/get opened (component/instance-key parent site item))
                               'expanded)))
  (list (state-of 'projects 'project-row) (state-of 'projects 'aside)
        (state-of 'other 'project-row)
        (try reason (reconcile-projects nil (list item item)) reason 'accepted)
        (try reason (reconcile-projects nil '(((name "Acme")))) reason 'accepted)
        (length (component/reconcile nil 'projects 'project-row
                  (list (record/with item 'placement 'pinned)
                        (record/with item 'placement 'regular))
                  ~disclosure project-options (function (row) (record/get row 'placement))))))
=> (t nil nil ambiguous-component-key missing-component-key 2)
```

## Restore a visit

```rbel code
(set activate-projects task-components/activate-projects)
(set projects-page task-components/projects-page)
(set activate-detail task-components/activate-detail)
(set detail-page task-components/detail-page)
```

Open Projects and expand Acme. Follow the task link, expand its
detail and supply a revised project and backlog while Projects is
inactive. The strings below come from newly supplied records. Only
the open flags survive the trip. The same Back step with Acme removed
must discard its state and display neither the label nor the backlog.

```rbel code
(define-function visit-projects ()
  (let start (activate-projects (navigation/start 'projects 4) projects)
    (let stacks (first (third (render/tree (projects-page start projects))))
      (navigation/dispatch start (button-event (first stacks))))))

(define-function visit-detail (history)
  (let detail (activate-detail (navigation/push history 'detail))
    (navigation/dispatch detail (button-event (render/tree (detail-page detail task))))))

(define-function history-stacks (history items)
  (first (third (render/tree (projects-page history items)))))
```

```rbel example=history-restoration
(with (home (visit-projects)
       detail (visit-detail home)
       updated (record/with task 'summary "Ship today")
       revised (record/with (second renamed) 'backlog (list updated))
       current (list (first renamed) revised (third renamed))
       back (activate-projects (navigation/back detail) current)
       rows (history-stacks back current)
       body (first (second (third (second rows))))
       next (activate-detail (navigation/forward back))
       allowed (rest projects)
       restricted (activate-projects (navigation/back detail) allowed)
       visible (history-stacks restricted allowed))
  (list (project-labels rows) (visible-sections rows)
        (= body (render/tree <~task-list `((tasks ,(list updated)) (row ,~task-row)) />))
        (= (navigation/entry detail) (navigation/entry next))
        (second (third (render/tree (detail-page next updated))))
        (render/tree (detail-page next nil))
        (project-labels visible) (visible-sections visible)
        (length (navigation/instances restricted))))
=> (("Initech" "Acme Labs" "Globex") (nil t nil) t t ("Ship today") nil
    ("Globex" "Initech") (nil nil) 2)
```

## Discard a forward path

Going Back and pushing Projects again replaces the forward path.
The new visit cannot receive events from the original visit. Its
disclosures start closed. The previous visit retains its own open disclosures.
A two-entry limit evicts the oldest visit after the next two pushes.

```rbel example=fresh-navigation
(with (original (visit-projects)
       detail (visit-detail original)
       previous (navigation/back detail)
       fresh (activate-projects (navigation/push previous 'projects) projects)
       stale (button-event (first (history-stacks original projects)))
       bounded (navigation/push (navigation/push (navigation/start 'projects 2) 'detail) 'projects))
  (list (!= (navigation/entry fresh) (navigation/entry original))
        (!= (navigation/entry fresh) (navigation/entry detail))
        (visible-sections (history-stacks fresh projects))
        (visible-sections (history-stacks (navigation/back fresh) projects))
        (= fresh (navigation/forward fresh))
        (record/get fresh 'future)
        (safe (navigation/dispatch fresh stale))
        (navigation/route (navigation/back (navigation/back bounded)))
        (safe (activate-projects (navigation/start 'projects 2 1) projects))))
=> (t t (nil nil nil) (t nil nil) t nil nil detail nil)
```
