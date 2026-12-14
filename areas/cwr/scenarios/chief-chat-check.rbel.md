# Check the scheduling conversation offline

Use the same replies from the model in two separate conversations.
Only one graph gives Chief booking permission.

```rbel code=chat-check
(load "chief-chat.rbel.md")

(def check--conversation (reserve expected)
  (withs (labels '("tuesday-10" "wait" "book")
          office (chat/open (fn (key prompt instructions) (pop labels)) reserve)
          graph (cadr (cwr/resolve--session (car office)))
          question "Find a time with Dan and Alice."
          confirmation "Go ahead and book it."
          suggestion (chat/send office question)
          first-review (chat/review office)
          pause (chat/send office "Wait, don’t book yet.")
          second-review (chat/review office)
          reply (chat/send office confirmation)
          checkpoint (car (cwr/get--graph-state graph))
          calls (chat/review office)
          booking (first (rev calls))
          session (car office)
          thread (office/read--resource session (cadr office) '(ask))
          refs (record/get thread 'message_refs)
          last-reply (office/read--resource session (car (rev refs)) '(ask)))
    (office/check--result 'conversation
      (list suggestion (map first-review (fn (row) (record/get row 'target)))
            pause (= first-review second-review)
            (map calls (fn (row) (record/get row 'message)))
            (record/get booking 'caller) (record/get booking 'grants)
            (record/get booking 'result) reply
            (record/get last-reply 'author_ref)
            (= (record/get last-reply 'reply_to_message_ref) (cadr (rev refs)))
            (= checkpoint (car (cwr/get--graph-state graph))))
      (list "Tuesday at 10 works for both. Shall I book 30 minutes?" '(dan alice)
            "I’ll leave the time open." t
            (list question question confirmation confirmation confirmation) 'chief '(reserve)
            expected
            (if reserve "Booked Tuesday at 10 with Dan and Alice for 30 minutes."
                "I can see the opening, but I don’t have permission to book on your calendar.")
            'chief t t))
    (if reserve
        (do (chat/send office confirmation)
            (office/check--result 'no-duplicate (chat/review office) calls))
        'denied)))

(check--conversation t '((minutes 30) (week next) (start tuesday-10) (guests (dan alice))))
(check--conversation nil '((reason permission-denied)))
```

## Choose the booker explicitly

Give Chief only one of the two permissions. Without delegation authority
the final row records the failed task. A direct booking would add a
calendar call and fail the check.

```rbel code=chat-delegation
(def check--delegation (delegate)
  (withs (labels '("tuesday-10" "scheduler")
          office (chat/open (fn (key prompt instructions) (pop labels)) (no delegate) delegate)
          question "Find a time with Dan and Alice."
          instruction "Have Scheduler book it."
          suggestion (chat/send office question)
          answer (chat/send office instruction)
          calls (chat/review office)
          last-call (car (rev calls))
          grant (record/get last-call 'grant))
    (office/check--result 'scheduler-search
      (map (list (first calls) (cadr calls))
        (fn (row) (list (record/get row 'caller) (record/get row 'grants))))
      '((scheduler (lookup)) (scheduler (lookup))))
    (office/check--result 'booking-instruction (record/get last-call 'message) instruction)
    (if delegate
        (office/check--result 'scheduler-confirmation
          (list answer (record/get last-call 'caller) (record/get last-call 'result)
                (record/get grant 'issuer) (record/get grant 'authority_ref)
                (= (record/get grant 'used_by) (record/get last-call 'invocation)))
          (list "Scheduler booked Tuesday at 10 with Dan and Alice for 30 minutes."
                'scheduler office/meeting 'chief 'share t))
        (office/check--result 'no-fallback
          (list answer (map calls (fn (row) (record/get row 'action))) (record/get last-call 'result))
          '("I couldn’t authorize Scheduler to book this meeting. Nothing was booked."
            (check--availability check--availability arrange--booking) ((reason delegation-denied)))))))

(check--delegation t)
(check--delegation nil)
```
