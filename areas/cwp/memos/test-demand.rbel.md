# Mounted graph demand

Use real button events and inspect the writer registry as well as
physical visits. Counters are root lookups, relationship opens, candidate
lookups, predicates, projected rows, assignee and available projections,
writer subscription starts and cancellations.

```rbel example=component-demand
(do
  (require "demand-fixture.rbel.md")
  (with (graph (demand-test/fixture) meter (list nil)
         group (demand-test/group graph (first demand-test/layout) meter)
         mounts demand-test/initial
         page nil events nil
         listen (function (status at value)
                  (set page value)
                  (bel/push (list status at) events))
         left (i2/mount--demand group demand-test/layout listen)
         right (i2/mount--demand group demand-test/layout (function (status at value) nil))
         slots (function () (length (first (third graph))))
         work (function () (let counts (demand-test/counts meter) (bel/xar meter nil) counts)))
    (left mounts '(0 2))
    (with (opened (list (slots) (work) (map (record/get page 'backlog)
                                        (function (row) (record/get row 'summary))))
           closed (demand-test/toggle mounts page 0))
      (right mounts '(0 2))
      (left closed '(0 2))
      (with (shared (list (slots) (work)))
        (right closed '(0 2))
        (with (stopped (list (slots) (work))
               before events)
          (demand-test/finish graph 108)
          (with (idle (list (identical? before events) (work))
                 done (demand-test/toggle closed page 1)
                 stale (left done '(0 1) '(completed))
                 ready (list page (slots) (work)))
            (left closed '(0 1))
            (stale)
            (with (ignored (list (slots) (work))
                   later (left done '(0 1) '(completed)))
              (later)
              (with (compact (list (slots) (work) (first (record/get page 'completed))))
                (left 'release)
                (right 'release)
                (list opened shared stopped idle ready ignored compact (slots))))))))))
=> ((1 (1 1 2 2 2 2 2 1 0) ("107" "108"))
    (1 (0 0 0 0 0 0 0 0 0))
    (0 (0 0 0 0 0 0 0 0 1))
    (t (0 0 0 0 0 0 0 0 0))
    (nil 0 (0 0 0 0 0 0 0 0 0))
    (0 (0 0 0 0 0 0 0 0 0))
    (1 (1 1 1 1 1 0 0 1 0)
       ((identity (release task "01940000-0000-7000-8000-000000000108"))
        (summary "108") (status done))) 0)
```

## Follow Acme

```rbel example=demand-stable-project
(do
  (require "demand-projects.rbel.md")
  (with (graph (demand-projects/fixture) lee (cwr/open--session graph 'lee)
         meter (list nil) host (i2/mapped--demand (cwr/demand-scope lee '(manage) meter) demand-projects/mapped)
         instances nil
         show (function (items)
                (set instances (task-components/reconcile-projects instances items))
                (host (demand-projects/keys items) instances '(0 2))
                (first (third (render/tree (task-components/project-list instances (host 'read))))))
         sections (function (rows) (map rows (function (row) (if (second (third row)) t nil))))
         original (show task-checks/projects)
         event (task-components/button-event (first original)))
    (set instances (task-components/update-page instances event))
    (with (expanded (show task-checks/projects)
           prior (first (third graph)))
      (bel/xar meter nil)
      (with (moved (show task-checks/reordered)
             continuity (list (identical? prior (first (third graph))) (demand-test/counts meter)))
        (demand-projects/rename lee)
        (with (updated (show task-checks/renamed)
               current (second (host 'read))
               retained (identical? prior (first (third graph))))
          (bel/xar meter nil)
          (with (replaced (show task-checks/replaced)
                 work (demand-test/counts meter))
            (host nil)
            (list (sections original) (sections expanded) (sections moved) continuity
                  retained (sections updated) (record/get current 'name)
                  (= (record/get current 'revision_ref)
                     (record/get (second task-checks/renamed) 'revision_ref))
                  (record/get (first (record/get current 'backlog)) 'summary)
                  (sections replaced) work (length (first (third graph))))))))))
=> ((nil nil nil) (t nil nil) (nil t nil) (t (0 0 0 0 0 0 0 0 0))
    t (nil t nil) "Acme Labs" t "Ship" (nil nil nil) (1 0 0 0 0 0 0 1 1) 0)
```

## Restore a navigation entry

The detail page needs its own task read. Renaming the project while
away must cause no reads for either page. Grant removal here replaces
the trusted configuration while away, before Back attempts activation.

```rbel example=demand-navigation
(do
  (require "demand-projects.rbel.md")
  (with (graph (demand-projects/fixture) lee (cwr/open--session graph 'lee)
         meter (list nil) items task-checks/projects
         home (task-components/activate-projects (navigation/start 'projects 4) items)
         detail (task-components/activate-detail (navigation/push home 'detail))
         detail-button (task-components/button-event
                         (render/tree (task-components/detail-page detail (record/create 'identity planning/item))))
         opened (navigation/dispatch detail detail-button)
         detail-plan (i2/compile--demand planning/publication 'planning '~task nil
                       task-components/detail-page 'detail)
         routes (record/create 'projects (list 'mapped demand-projects/mapped nil)
                               'detail (list 'single detail-plan (third planning/item)))
         scope (cwr/demand-scope lee '(manage) meter)
         host (i2/navigation--demand scope routes)
         show (function (history)
                (host history (demand-projects/keys items (navigation/entry history)) '(0 1)))
         report (function ()
                  (let stats (list (length (first (third graph))) (demand-test/counts meter))
                    (bel/xar meter nil) stats))
         rows (show home)
         start (report)
         event (task-components/button-event
                 (first (first (third (render/tree (task-components/projects-page home rows))))))
         expanded (navigation/dispatch home event)
         projects (show expanded)
         active (report)
         away (task-components/activate-detail (navigation/push expanded 'detail))
         closed (host away)
         left (report)
         changed (navigation/dispatch away detail-button)
         task (host changed)
         detail-stats (report))
    (demand-projects/rename lee)
    (with (hidden (report)
           back (navigation/back changed)
           restored (show back)
           returned (report)
           forward (navigation/forward back)
           again (host forward)
           next (report)
           fresh (task-components/activate-projects (navigation/push forward 'projects) items)
           independent (show fresh)
           resumed (show back)
           peer-value nil
           peer (scope (first demand-projects/mapped) (third planning/project)
                  (function (status at value) (set peer-value value))))
      (report)
      (peer '((backlog (0 1))))
      (host nil)
      (let retained (list (report) (record/get peer-value 'name))
        (peer 'release)
        (host forward)
        (report)
      (bel/xar graph (record/with (first graph) 'grants nil))
      (list start active left detail-stats hidden returned next
            (record/get task 'summary)
            (record/get (first restored) 'name)
            (record/get (first (record/get (first restored) 'backlog)) 'summary)
            (= task again) (not (get 'backlog (first independent)))
            retained (show (navigation/back forward)) (report))))))
=> ((3 (3 0 0 0 0 0 0 3 0)) (3 (0 1 1 0 1 1 1 0 0))
    (0 (0 0 0 0 0 0 0 0 3)) (1 (1 0 0 0 0 0 0 1 0))
    (1 (0 0 0 0 0 0 0 0 0)) (3 (3 1 1 0 1 1 1 3 1))
    (1 (1 0 0 0 0 0 0 1 3))
    "Ship" "Acme Labs" "Ship" t t ((1 (0 0 0 0 0 0 0 0 2)) "Acme Labs") nil (0 (0 0 0 0 0 0 0 0 1)))
```

## Check the owner guard, omitted fields and revocation

The kitchen-sink example is named Release and never reaches this
branch. Infer the guard from the helper, then activate it on a real
rename. The guarded branch first becomes visible at the same checkpoint as
the changed heading. An audience-only edit under Lee preserves every
projected value. The mutation target still advances to its new revision.
Removing Sam's read grant terminates his watch on the next commit.

```rbel example=demand-authorization
(do
  (require "demand-projects.rbel.md")
  (with (graph (demand-projects/fixture) lee (cwr/open--session graph 'lee)
         meter (list nil)
         tasks task-components/~task-list
         compact task-components/~compact-task-row
         ready? (function (item) (= (record/get item 'name) "Acme Labs"))
         conditional (function (project)
                       (when (ready? project)
                         <tasks `((tasks ,(record/get project 'backlog)) (row ,compact)) />))
         guarded (i2/compile--demand planning/publication 'planning '~project
                   '((backlog (backlog nil nil))) conditional)
         leases (function (actor grants receiver)
                  ((cwr/open--demand (cwr/open--session graph actor) grants guarded
                     (third planning/project) meter) receiver))
         log nil
         lease (leases 'lee '(manage) (function (status at value)
                   (bel/push (list status at value) log)))
         window '((backlog (0 1))))
    (lease window)
    (with (initial (list (third (first log)) (demand-test/counts meter)))
      (demand-projects/rename lee)
      (with ((status at page) (first log) before log
             reviewer nil review (leases 'pat '(review)
                                   (function (status at value) (set reviewer value)))
             events nil sam (leases 'sam '(work)
                              (function (status at value) (bel/push status events)))
             revision (demand-test/revision (third planning/project) 233))
        (review window)
        (review 'release)
        (sam window)
        (bel/xar graph (record/with (first graph) 'grants
                         (filter (record/get (first graph) 'grants) (function (item) (!= (first item) 'work)))))
        (cwr/write--entity-revisions lee
          (list (list revision (first guarded)
                 '((name "Acme Labs") (backlog (cwp://01940000-0000-7000-8000-000000000031)))
                 '(lee sam))) '(manage))
        (with (current (lease 'revision) subscriptions (length (first (third graph))))
          (lease 'release)
          (list initial status at (record/get page 'name)
                (record/get (first (record/get page 'backlog)) 'summary)
                reviewer (identical? log before) (= revision current) events subscriptions
                (length (first (third graph)))))))))
=> ((((name "Acme")) (1 0 0 1 0 0 0 1 0)) ok 6 "Acme Labs" "Ship"
    ((name "Acme Labs") (backlog nil)) t t (unavailable ok) 1 0)
```

## Named and unused children

Render the real page and wrapper functions with committed records.
The preview drops both a named sidebar and its last child. Either would
need a relationship. A projection of just the name suffices.

```rbel example=demand-layouts
(do
  (bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
  (require "~bfds")
  (require "demand-projects.rbel.md")
  (with (graph (demand-projects/fixture) meter (list nil)
         preview task-components/~preview cards task-components/~card-list
         section task-components/~section tasks task-components/~task-list
         compact task-components/~compact-task-row
         component
         (function (project)
           <preview `((header ,<~bfds/Text>(record/get project 'name)</~bfds/Text>)
                      (sidebar ,<tasks `((tasks ,(record/get project 'completed)) (row ,compact)) />))>
             "One"
             "Two"
             <tasks `((tasks ,(record/get project 'backlog)) (row ,compact)) />
           </preview>)
         compiled (i2/compile--demand planning/publication 'planning '~project
                    '((backlog (backlog nil nil)) (completed (backlog nil nil)))
                    component)
         data nil receive (function (status at value) (set data value))
         unused ((demand-test/group graph compiled meter) receive))
    (unused nil)
    (unused 'release)
    (with (tree (render/tree (component data)) counts (demand-test/counts meter)
           live ((demand-test/group graph demand-test/plan meter) receive))
      (live '((backlog (0 1)) (completed (0 1))))
      (let (heading sidebar body footer) (third (render/tree (task-components/page data)))
        (live 'release)
        (list (third compiled) tree counts heading sidebar footer
              (length (third (first body)))
              (first (render/tree
                       <cards>
                         <section '((title "Preview"))>
                           <tasks `((tasks ,(record/get data 'backlog)) (row ,compact)) />
                         </section>
                       </cards>)))))))
=> (nil (bfds/Stack nil ("Two" (bfds/Text nil ("Acme")) "One"))
    (1 0 0 0 0 0 0 1 1) "Acme" "Tasks" "End" 2 bfds/Stack)
```

## Move a window and update a visible row

The same root lease follows two windows. Offset one skips the newest
authorized candidate. Going back restores the stable identity. Assigning
the task keeps its key, updates the child revision and changes its controls.

```rbel example=demand-window
(do
  (require "demand-fixture.rbel.md")
  (with (graph (demand-test/fixture) meter (list nil) page nil
         group (demand-test/group graph demand-test/plan meter)
         lease (group (function (status at row) (set page row)))
         row (function () (first (record/get page 'backlog)))
         latest '((backlog (0 1))))
    (lease latest)
    (with (key (record/get (row) 'identity) offer (record/get (row) 'available))
      (bel/xar meter nil)
      (lease '((backlog (1 1))))
      (with (older (record/get (row) 'summary) work (demand-test/counts meter)
             revision (demand-test/revision (third key) 731))
        (lease latest)
        (cwr/mutate--entity (cwr/open--session graph 'lee) key 'assign '((to sam)) '(manage) revision)
        (with (current (record/get (record/get (lease 'revisions) 'backlog) key)
               rendered (render/tree (task-components/page page)))
          (lease 'release)
          (list offer older work (= key (record/get (row) 'identity)) (= revision current)
                (record/get (row) 'assignee) (record/get (row) 'available)
                (first rendered) (length (first (third graph)))))))))
=> ((assign) "107" (0 1 2 2 1 1 1 0 0) t t ((name "sam")) nil bfds/Page 0)
```
