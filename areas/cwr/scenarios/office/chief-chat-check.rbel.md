# Check the scheduling conversation offline

Use the same replies from the model in two separate conversations.
Only one graph gives Chief booking permission.

```rbel code=chat-check
(require "chief-chat.rbel.md")

(define-function check--conversation (reserve expected)
  (with (labels '("tuesday-10" "wait" "book")
          office (scenarios/office/open--chat (function (key prompt instructions) (bel/pop labels)) reserve)
          graph (second (cwr/resolve--session (first office)))
          question "Find a time with Dan and Alice."
          confirmation "Go ahead and book it."
          suggestion (scenarios/office/send--message office question)
          first-review (scenarios/office/review--chat office)
          pause (scenarios/office/send--message office "Wait, don’t book yet.")
          second-review (scenarios/office/review--chat office)
          reply (scenarios/office/send--message office confirmation)
          checkpoint (first (cwr/get--graph-state graph))
          calls (scenarios/office/review--chat office)
          booking (first (reverse calls))
          randall-session (first office)
          thread (cwr/read--resource randall-session (second office))
          refs (record/get thread 'message_refs)
          last-reply (cwr/read--resource randall-session (first (reverse refs))))
    (scenarios/office/check--result 'chief-waits-for-confirmation
      (list suggestion (map first-review (function (row) (record/get row 'target)))
            pause (= first-review second-review)
            (map calls (function (row) (record/get row 'message)))
            (record/get booking 'caller) (record/get booking 'grants)
            (record/get booking 'result) reply
            (record/get last-reply 'author_ref)
            (= (record/get last-reply 'reply_to_message_ref) (second (reverse refs)))
            (= checkpoint (first (cwr/get--graph-state graph))))
      (list "Tuesday at 10 works for both. Shall I book 30 minutes?" '(dan alice)
            "I’ll leave the time open." t
            (list question question confirmation confirmation confirmation) 'chief '(reserve)
            expected
            (if reserve "Booked Tuesday at 10 with Dan and Alice for 30 minutes."
                "I can see the opening, but I don’t have permission to book on your calendar.")
            'chief t t))
    (if reserve
        (do (scenarios/office/send--message office confirmation)
            (scenarios/office/check--result 'chief-does-not-book-twice (scenarios/office/review--chat office) calls))
        'denied)))

(check--conversation t '((minutes 30) (week next) (start tuesday-10) (guests (dan alice))))
(check--conversation nil '((reason permission-denied)))
```

## Choose the booker explicitly

Give Chief only one of the two permissions. Without delegation authority
the final row records the failed task. A direct booking would add a
calendar call and fail the check.

```rbel code=chat-delegation
(define-function check--delegation (delegate)
  (with (labels '("tuesday-10" "scheduler")
          office (scenarios/office/open--chat (function (key prompt instructions) (bel/pop labels)) (not delegate) delegate)
          question "Find a time with Dan and Alice."
          instruction "Have Scheduler book it."
          suggestion (scenarios/office/send--message office question)
          answer (scenarios/office/send--message office instruction)
          calls (scenarios/office/review--chat office)
          last-call (first (reverse calls))
          grant (record/get last-call 'grant))
    (scenarios/office/check--result 'scheduler-uses-its-own-lookup-grant
      (map (list (first calls) (second calls))
        (function (row) (list (record/get row 'caller) (record/get row 'grants))))
      '((scheduler (lookup)) (scheduler (lookup))))
    (scenarios/office/check--result 'booking-links-to-randalls-instruction (record/get last-call 'message) instruction)
    (if delegate
        (scenarios/office/check--result 'scheduler-books-with-a-one-use-grant
          (list answer (record/get last-call 'caller) (record/get last-call 'result)
                (record/get grant 'issuer) (record/get grant 'authority_ref)
                (= (record/get grant 'used_by) (record/get last-call 'invocation)))
          (list "Scheduler booked Tuesday at 10 with Dan and Alice for 30 minutes."
                'scheduler scenarios/office/tuesday-meeting 'chief 'share t))
        (scenarios/office/check--result 'chief-does-not-substitute-a-direct-booking
          (list answer (map calls (function (row) (record/get row 'action))) (record/get last-call 'result))
          '("I couldn’t authorize Scheduler to book this meeting. Nothing was booked."
            (check--availability check--availability arrange--booking) ((reason delegation-denied)))))))

(check--delegation t)
(check--delegation nil)
```
