# Check the scheduling conversation offline

Use the same replies from the model in two separate conversations.
Only one graph gives Chief booking permission.

```rbel code=chat-check
(namespace nil)
(load "chief-chat.rbel.md")

(def chat/check (reserve expected)
  (withs (labels '("tuesday-10" "wait" "book")
          office (chat/open (fn (key prompt instructions) (pop labels)) reserve)
          graph (cadr (cwr/resolve--session (car office)))
          question "Find a time with Dan and Alice."
          confirmation "Go ahead and book it."
          suggestion (chat/say office question)
          first-review (chat/review office)
          pause (chat/say office "Wait, don’t book yet.")
          second-review (chat/review office)
          reply (chat/say office confirmation)
          checkpoint (car (cwr/get--graph-state graph))
          calls (chat/review office)
          booking (caddr calls)
          session (car office)
          thread (graph-walkthrough/read session (cadr office) '(ask))
          refs (record/get thread 'message_refs)
          last-reply (graph-walkthrough/read session (car (rev refs)) '(ask)))
    (graph-walkthrough/expect 'conversation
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
            (list question question confirmation) 'chief '(reserve)
            expected
            (if reserve "Booked Tuesday at 10 with Dan and Alice for 30 minutes."
                "I can see the opening, but I don’t have permission to book on your calendar.")
            'chief t t))
    (if reserve
        (do (chat/say office confirmation)
            (graph-walkthrough/expect 'no-duplicate (chat/review office) calls))
        'denied)))

(chat/check t '((minutes 30) (week next) (start tuesday-10) (guests (dan alice))))
(chat/check nil '((reason permission-denied)))
```
