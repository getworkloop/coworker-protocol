# Reopen a team graph

Run the [log host](../../../rbel-log/README.md) twice against a fresh
SQLite file from the repository root. The first process declares a type
and writes a checklist, then rebinds the task name. The second starts with the original planning
pack, recovers the checklist from the log and edits it using the
recovered definition. Both processes run the original compiled query
and check that the task name points to the new definition.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml
database=$(mktemp)
projects/rbel-log/target/debug/rbel-log "$database" projects/cwp-launch/examples/projects/replay.rbel.md
projects/rbel-log/target/debug/rbel-log "$database" projects/cwp-launch/examples/projects/replay.rbel.md
```

```rbel code
(namespace replay)
(require "~@/projects/cwp-launch/examples/projects/team.rbel.md")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/areas/cwr/entity-query.rbel.md")
(require "~@/projects/teamworkloop/i2/planning/operations.rbel.md")

(define-function check--publication (graph session)
  (with (schema (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph)))
         pin (cwp/resolve--entity-name schema 'planning '~task)
         result (cwr/execute--entity-query session '(inspect) planning-i2/query '((id 1))))
    (unless (and (= pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73abd3460745)))
                 (= result '((backlog (((status ready) (summary "Build")))) (name "Release"))))
      (error 'unexpected-task-publication))))

(define-function check--item (session checkpoint version label)
  (with (view (cwr/open--entity-index session '(inspect))
         item (view 'read '(alpha checklist 1)))
    (unless (and (= (record/get item 'checkpoint_ref) checkpoint)
                 (= (record/get item 'version_ref) version)
                 (= (record/get item 'definition_ref) 'cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a)
                 (= (record/get item 'data) (record/create 'label label)))
      (error 'unexpected-checklist))))

(with (existing (log/read "log" 0)
       graph (team/create--graph 'alpha t))
  (graph-log/open graph "log" "planning-v1")
  (let lee (cwr/open--session graph 'lee)
    (if existing
        (do
          (check--item lee 4 2 "Review")
          (cwr/write--entities lee '(((alpha checklist 1) ((label "Reviewed")) (lee))) '(edit))
          (check--item lee 5 5 "Reviewed")
          (rbel/write-text "Replayed and updated" rbel/stdout))
        (do
          (cwr/define--entities lee (team/describe--type 'alpha 'checklist
      '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73d203277c97@01a2c7e6-dd36-7683-8cbe-73d396dd449a)) 'label 'text) '(define))
          (cwr/write--entities lee '(((alpha checklist 1) ((label "Review")) (lee))) '(edit))
          (cwr/write--entities lee
            '(((alpha project 1) ((name "Release") (backlog ((alpha task 9)))) (lee))
              ((alpha task 9) ((summary "Build") (status ready) (project_ref (alpha project 1))) (lee)))
            '(edit))
          (cwr/define--entities lee (team/expand--task) '(define))
          (check--item lee 4 2 "Review")
          (rbel/write-text "Created" rbel/stdout)))
    (check--publication graph lee)
    (rbel/write-text (list \lf) rbel/stdout)))
```
