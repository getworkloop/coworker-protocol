# Post and reopen

Run from the repository root. Each invocation opens a fresh pair of
sessions. The first process exits without running an assistant. The
second sees its event, posts a linked reply and retries both writes.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml --bin rbel-log
database=$(mktemp)
projects/rbel-log/target/debug/rbel-log "$database" projects/conversations/replay.rbel.md
projects/rbel-log/target/debug/rbel-log "$database" projects/conversations/replay.rbel.md
```

```rbel code
(namespace conversation-replay)
(require "~@/projects/conversations/pack.rbel.md")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(with (existing (log/read "log" 0)
       graph (graph-log/open (conversations/fresh 'personal) "log" "personal-v1")
       visitor (cwr/open--session graph 'visitor)
       worker (cwr/open--session graph 'coworker)
       room '(personal conversation 0)
       request '((send_id "demo") (text "How should I prepare for Acme?"))
       source '(personal message 1)
       reply (record/create 'send_id "answer" 'text "Rehearse Acme's walkthrough." 'reply_to source))
  (when existing
    (unless (= source (record/get (first (conversations/transcript visitor room '(visitor))) 'message_ref))
      (error 'missing-message)))
  (unless (= source (record/get (conversations/send visitor room request '(visitor)) 'message_ref))
    (error 'duplicate-send))
  (let events (conversations/events worker '(coworker))
    (unless (and (= 1 (length events)) (= source (record/get (first events) 'source_message_ref)))
      (error 'wrong-delivery)))
  (when existing
    (conversations/send worker room reply '(coworker))
    (conversations/send worker room reply '(coworker))
    (let rows (conversations/transcript visitor room '(visitor))
      (unless (and (= 2 (length rows)) (= source (record/get (second rows) 'reply_to)))
        (error 'wrong-transcript))))
  (rbel/write-text (if existing "Reopened and verified linked reply" "Saved without assistant") rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))
```
