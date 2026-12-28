# Check coordination inputs

Run `deno run -A projects/teamworkloop/io.ts test_coordination_input`
after building the host.

```rbel code
(namespace test-coordination)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(require "~@/projects/teamworkloop/coordination-input.rbel.md")

(set rules (coordination/policy (append project "/coordination.rbel.md")))
(fixture/assert-equal (length rules) 6)
(fixture/assert-equal (first rules) '("allow" "assistant" 7 "send"))
(fixture/assert-equal (first (drop rules 5)) '("deny" "assistant" 42 "branch"))
```

A damaged denial, extra form or second block invalidates the entire policy.

```rbel code
(set file (append fixture/root "/policy")
     open "```rbel code=grants" close "```" nl (list \lf)
     row "(\"allow\" \"assistant\" 1 \"send\")"
     body (append "'(" row ")"))
(define-function block (text) (append open nl text nl close))
(fixture/assert-equal (coordination/policy file) nil)
(io "create" file (append "# Grants" nl (block body)))
(fixture/assert-equal (coordination/policy file) '(("allow" "assistant" 1 "send")))
(each bad (list (block (append "'(" row " (\"deny\" \"assistant\" 2))"))
                (block (append body " (\"deny\" \"assistant\" 2 \"send\")"))
                (block (append "'(" row))
                (block (append "'(" row " (run \"assistant\" 2 \"send\"))"))
                (block (append "(" row ")"))
                (append open nl body)
                (append (block body) nl (block body))
                (append (block body) nl "~~~sh" nl "~~~")
                body)
  (io "create" (append file ".new") bad)
  (io "rename" (append file ".new") file)
  (fixture/assert-equal (coordination/policy file) nil))
```

The model supplies content, never the sender, policy or a schedule.

```rbel code
(define-function ask (text . extra)
  (coordination/request "cwr_send_message"
    (append (record/create "conversation_id" 3 "request_id" "ask" "text" text) extra)))
(fixture/assert-equal (ask "@reviewer check") '("send" 3 "ask" "@reviewer check" 0 "reviewer"))
(fixture/assert-equal (ask "@reviewer check" '("return_on" "post"))
  '("start" 3 "ask" "@reviewer check" 0 "reviewer"))
(fixture/assert-equal (ask "check" '("return_on" "other")) nil)
(define-function withdraw (source . extra)
  (coordination/request "cwr_stop_invocation"
    (append (record/create "conversation_id" 3 "request_id" "cancel" "message_id" source) extra)))
(fixture/assert-equal (withdraw 9) '("stop" 3 "cancel" "-" 9 "-"))
(fixture/assert-equal (withdraw 0) nil)
(fixture/assert-equal (withdraw 9 '("sender" "dan")) nil)
(fixture/assert-equal (ask "FYI @reviewer") '("send" 3 "ask" "FYI @reviewer" 0 "-"))
(fixture/assert-equal (coordination/request "cwr_permissions" '(("conversation_id" 3)))
  '("permissions" 3 "-" "-" 0 "-"))
(fixture/assert-equal (coordination/request "cwr_create_branch"
  '(("text" "QA") ("message_id" 9) ("request_id" "qa-1") ("conversation_id" 3)))
  '("branch" 3 "qa-1" "QA" 9 "-"))
(fixture/assert-equal (coordination/request "cwr_send_message"
  '(("conversation_id" 3) ("request_id" "ask") ("sender" "randall"))) nil)
(fixture/assert-equal (coordination/request "cwr_send_message"
  '(("conversation_id" 3) ("request_id" "ask") ("request_id" "again"))) nil)
(fixture/assert-equal (ask "check" '("sender" "randall")) nil)
(fixture/assert-equal (ask "check" '("grants" ())) nil)
(fixture/assert-equal (ask "  ") nil)
(each text '("@assistant every hour, repeat" "@assistant cancel chat:3")
  (fixture/assert-equal (ask text) (list "send" 3 "ask" text 0 "assistant")))
(fixture/assert-equal (coordination/request "cwr_permissions" '(("conversation_id" 0))) nil)
(fixture/assert-equal (coordination/request "cwr_send_message"
  '(("conversation_id" 3) ("request_id" "") ("text" "check"))) nil)
(define-function branch (title)
  (coordination/request "cwr_create_branch"
    (record/create "conversation_id" 3 "message_id" 9 "request_id" "qa-1" "text" title)))
(fixture/assert-equal (branch "QA") '("branch" 3 "qa-1" "QA" 9 "-"))
(fixture/assert-equal (branch (append "QA" nl "check")) nil)
(let title (append "1234567890123456789012345678901234567890"
                   "123456789012345678901234567890123456789")
  (fixture/assert-equal (second (branch (append title "a"))) 3)
  (fixture/assert-equal (branch (append title "🌍")) nil))
(set target '(("conversation_id" 3) ("request_id" "edit")))
(fixture/assert-equal (coordination/request "cwr_archive_branch" target) '("archive" 3 "edit" "-" 0 "-"))
(fixture/assert-equal (coordination/request "cwr_restore_branch" target) '("restore" 3 "edit" "-" 0 "-"))
(fixture/assert-equal (coordination/request "cwr_archive_branch" (prepend target '("sender" "dan"))) nil)
(fixture/assert-equal (coordination/request "cwr_rename_branch" (prepend target '("text" "Next")))
  '("rename" 3 "edit" "Next" 0 "-"))
(fixture/assert-equal (coordination/request "cwr_rename_branch"
  (prepend target (list "text" (append "Bad" nl "title")))) nil)
(say "Coordination inputs passed")
```
