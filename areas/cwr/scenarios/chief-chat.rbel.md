# Ask Chief before booking

You want half an hour with Dan and Alice next week. You’d like to see
the time before you commit. What happens if Chief can find a time but
can’t reserve it?

Start `./coworkers/bin/rbel` from the repository development shell with
a signed-in Codex CLI. Paste these forms one at a time. Each message
sends the conversation so far and the sample scheduling details to Codex.
Use a model available to your account. The calendars live in memory and
send no invitations.

```lisp
(load "areas/cwr/scenarios/chief-chat.rbel.md")
(set office (chat/start "gpt-6.1-terra"))
(chat/send office "Find a time with Dan and Alice.")
(chat/review office)
(chat/send office "Go ahead and book it.")
(chat/review office)
```

After the first message, look for two availability checks and no booking.
After the second, look for Chief’s request to Randall’s calendar under
`reserve`. Try “Wait, don’t book yet” before you confirm.

Now start a second conversation. Passing `nil` leaves out Chief’s booking
grant. The same confirmation should produce a denial. Compare the two
records. Your message tells Chief what you want. The calendar still
requires permission.

```lisp
(set limited (chat/start "gpt-6.1-terra" nil))
(chat/send limited "Find a time with Dan and Alice.")
(chat/send limited "Go ahead and book it.")
(chat/review limited)
```

## Follow the booking request

We reuse the [calendar walkthrough](chief.rbel.md). CWR can finish a
request immediately with a denial. Only a pending request goes to the
calendar for execution.

```rbel code=chat-book
(namespace chat)
(load "chief.rbel.md")
(load "../adapters/model-response.rbel.md")

(def read--record (session ref)
  (office/read--resource session ref '(respond)))

(def book--meeting (session parent meeting)
  (withs (graph (cadr (cwr/resolve--session session))
          work (cwr/request--invocation session 'randall-calendar 'book--meeting
                 (record/create 'request_id (prs parent) 'input meeting
                                'parent_invocation_ref parent) '(reserve))
          outcome (or (record/get (read--record session work) 'final_outcome_ref)
                      (cwr/run--invocation
                        (cwr/open--session 'local graph 'randall-calendar 'booking-app)
                        work '(calendar-run))))
    (read--record session outcome)))
```

## Remember the proposal

This conversation covers one meeting. Chief asks both calendars and
chooses a time from their replies. We check the choice and keep the
proposal in this conversation’s handler. Only a later message can
trigger a booking. Codex interprets the follow-up, so try changing the
wording. CWR checks authority independently. The walkthrough supplies the wording
of Chief’s replies from the selected time and the actual calendar outcome.

```rbel code=chat-provider
(def format--time (meeting)
  (let slot (record/get meeting 'start)
    (if (id slot 'tuesday-10) "Tuesday at 10" (prs slot))))

(def create--provider (turn)
  (with (proposal nil booked nil)
    (fn (session parent action input contract)
      (let answer
        (fn (key prompt instructions)
          (if booked (append "I already booked " (format--time proposal) " with Dan and Alice.")
              (no proposal)
              (withs (dan (chief/ask--calendar session parent 'dan 'check--availability office/query '(check))
                      alice (chief/ask--calendar session parent 'alice 'check--availability office/query '(check))
                      label (turn key (append prompt " Dan offers " (prs dan) ". Alice offers " (prs alice))
                              "Use no tools. For a request to find a time with Dan and Alice, return just the shared slot label. Otherwise return wait.")
                      slot (car (some (fn (time) (= label (prs time))) (common dan alice))))
                (if slot
                    (do (set proposal (record/with office/query 'start slot 'guests '(dan alice)))
                        (append (format--time proposal) " works for both. Shall I book 30 minutes?"))
                    "I haven’t proposed a time. Ask me to find a time with Dan and Alice."))
              (= "book" (turn key prompt
                   "Use no tools. Return exactly book only if Randall's latest message explicitly confirms Chief's proposed meeting. For questions, changes, or uncertainty return wait."))
              (let outcome (book--meeting session parent proposal)
                (if (= 200 (record/get outcome 'status_code))
                    (do (set booked t) (append "Booked " (format--time (record/get outcome 'result)) " with Dan and Alice for 30 minutes."))
                    (= 403 (record/get outcome 'status_code))
                    "I can see the opening, but I don’t have permission to book on your calendar."
                    "The calendar didn’t confirm the booking."))
              "I’ll leave the time open."))
        (cwr/generate--model-response answer 'chief session parent
          (record/get input 'source_message_ref) (record/get input 'conversation_ref)
          nil '(respond) '(reply) (fn (stage) nil))))))
```

## Open the conversation

Randall and Chief share a conversation. Each fresh graph gets its own
handler and grants. The calendars keep their original software integrations.

```rbel code=chat-open
(def open (turn (o reserve t))
  (withs (base office/pack
          assistant (cwp/define--coworker
            (record/create 'ref 'chief 'actions (record/create 'respond_to--message cwp/respond-to-message-action)
              'integrations '((chief-ai model provider)) 'default_integration 'chief-ai))
          pack (cwp/define--pack
            (record/with base
              'coworkers (map (record/get base 'coworkers)
                           (fn (who) (if (id 'chief (record/get who 'ref)) assistant who)))
              'capabilities (append (record/get base 'capabilities)
                              '(create--conversation send-message respond_to--message reply_to--message))
              'resources '((conversations
                             ((data ((action create--conversation)
                                     (participants ((cwp/ref randall) (cwp/ref chief)))
                                     (inboxes (((cwp/ref chief) (cwr/resource inbox))))))
                              (readers (randall))))
                           (inbox ((data ((items nil))) (readers (chief)))))))
          week office/setup
          setup (record/with week
                  'grants (append '((talk randall (create--conversation send-message respond_to--message))
                                    (reply chief (reply_to--message)))
                            (keep (fn (grant) (or reserve (no (id (car grant) 'reserve))))
                                  (record/get week 'grants)))
                  'execution_grants (cons '((chief chief-ai) (respond)) (record/get week 'execution_grants)))
          graph (cwr/create--graph pack setup
                  (list '(rbel-session session nil)
                        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
                        (list 'model 'provider (create--provider turn))))
          owner (cwr/open--session 'local graph 'randall 'randall-repl)
          thread (cwr/create--conversation owner (cwr/get--graph-resource-ref graph 'conversations)))
    (list owner thread)))
(export open)
(def start (model (o reserve t))
  (chat/open (fn (key prompt instructions)
               (codex-app-server/model-turn key prompt instructions model)) reserve))
(export start)
(def send ((owner thread) text) (cwr/send--prompt owner thread text))
(export send)
```

## Inspect the work as Chief

The local demo host can open Chief’s session. Randall sees the conversation,
while Chief can also read the calendar requests. Each row below links a
calendar action to the message that prompted it and shows the grant
presented and the calendar result. A denied request records the attempted
grant. Reading these records never runs the calendar again.

```rbel code=chat-review
(def review ((owner thread))
  (withs (graph (cadr (cwr/resolve--session owner))
          session (cwr/open--session 'local graph 'chief 'chief-ai)
          requests (caddr (cwr/get--graph-state graph))
          calls (keep (fn (entry) (mem (car (car entry)) '(check--availability book--meeting))) requests))
    (map (rev calls)
      (fn (entry)
        (withs (work (read--record session (caddr entry))
                parent (read--record session (record/get work 'parent_invocation_ref))
                source (read--record session (record/get parent 'source_message_ref))
                outcome (read--record session (record/get work 'final_outcome_ref)))
          (record/create 'message (record/get source 'text)
                         'caller (record/get work 'caller_ref)
                         'target (record/get work 'target_ref)
                         'action (record/get work 'action)
                         'grants (record/get work 'requested_grant_refs)
                         'result (record/get outcome 'result)))))))
(export review)
```

Run the [offline conversation checks](chief-chat-check.rbel.md) with
`./coworkers/bin/rbel areas/cwr/scenarios/chief-chat-check.rbel.md`.
They cover a pause, a confirmation, a repeated confirmation and a denial.
