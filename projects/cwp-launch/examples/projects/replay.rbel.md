# Reopen a team graph

Run the [log host](../../../rbel-log/README.md) twice against a fresh
SQLite file from the repository root. The first process declares a type
and writes a checklist. The second starts with the original planning
pack, recovers the checklist from the log and edits it using the
recovered definition.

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
(require "~@/areas/cwr/entity-index.rbel.md")

(define-function check--item (session version label)
  (with (view (cwr/open--entity-index session '(inspect))
         item (view 'read '(alpha checklist 1)))
    (unless (and (= (record/get item 'checkpoint_ref) version)
                 (= (record/get item 'version_ref) version)
                 (= (record/get item 'type) '(checklist (alpha checklist original)))
                 (= (record/get item 'data) (record/create 'label label)))
      (error 'unexpected-checklist))))

(with (existing (log/read "log" 0)
       graph (team/create--graph 'alpha t))
  (graph-log/open graph "log" "planning-v1")
  (let lee (cwr/open--session graph 'lee)
    (if existing
        (do
          (check--item lee 2 "Review")
          (cwr/write--entities lee '(((alpha checklist 1) ((label "Reviewed")) (lee))) '(edit))
          (check--item lee 3 "Reviewed")
          (rbel/write-text "Replayed and updated" rbel/stdout))
        (do
          (cwr/define--entities lee (team/describe--type 'alpha 'checklist 'label 'text) '(define))
          (cwr/write--entities lee '(((alpha checklist 1) ((label "Review")) (lee))) '(edit))
          (check--item lee 2 "Review")
          (rbel/write-text "Created" rbel/stdout)))
    (rbel/write-text (list \lf) rbel/stdout)))
```
