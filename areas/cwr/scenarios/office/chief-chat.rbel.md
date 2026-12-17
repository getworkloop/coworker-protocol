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
(bel/load "areas/cwr/scenarios/office/chief-chat.rbel.md")
(set office (scenarios/office/start--chat "gpt-6.1-terra"))
(scenarios/office/send--message office "Find a time with Dan and Alice.")
(scenarios/office/review--chat office)
(scenarios/office/send--message office "Go ahead and book it.")
(scenarios/office/review--chat office)
```

After the first message, look for two availability checks and no booking.
After confirmation, Scheduler checks both guests again. Look for Chief’s request to Randall’s calendar under
`reserve`. Try “Wait, don’t book yet” before you confirm.

Now start a second conversation. Passing `nil` leaves out Chief’s booking
grant. The same confirmation should produce a denial. Compare the two
records. Your message tells Chief what you want. The calendar still
requires permission.

```lisp
(set limited (scenarios/office/start--chat "gpt-6.1-terra" nil))
(scenarios/office/send--message limited "Find a time with Dan and Alice.")
(scenarios/office/send--message limited "Go ahead and book it.")
(scenarios/office/review--chat limited)
```

## “Have Scheduler book it.”

Try [the delegation walkthrough](delegation.rbel.md) first if you want
to see the permission checks without Codex. The third argument to
`scenarios/office/start--chat` controls Chief’s authority to issue a grant. The second
controls Chief’s own ability to book. Here Chief can delegate even
though Chief cannot book directly.

```lisp
(set delegated (scenarios/office/start--chat "gpt-6.1-terra" nil t))
(scenarios/office/send--message delegated "Find a time with Dan and Alice.")
(scenarios/office/send--message delegated "Have Scheduler book it.")
(scenarios/office/review--chat delegated)
```

Now try `(scenarios/office/start--chat "gpt-6.1-terra" t nil)` in a fresh conversation.
Chief can book directly but must decline the request to have Scheduler
book. Check that the trace ends at the denial.

```rbel code=chat-book
(namespace scenarios)
(require "scheduler.rbel.md")
(require "~@/areas/cwr/adapters/model-response.rbel.md")
```

## Remember the proposal

This conversation covers one meeting. Chief asks Scheduler for
shared times and chooses from its reply. We check the choice and keep the
proposal in this conversation’s handler. Only a later message can
trigger a booking. Codex interprets the follow-up, so try changing the
wording. CWR checks authority independently. The walkthrough supplies the wording
of Chief’s replies from the selected time and the actual calendar outcome.

```rbel code=chat-provider
(define-function format--time (meeting)
  (let slot (record/get meeting 'start)
    (if (identical? slot 'tuesday-10) "Tuesday at 10"
        (identical? slot 'friday-3) "Friday at 3" (to-text slot))))

(define-function create--provider (turn)
  (bel/with (proposal nil booked nil)
    (function (session parent action input contract)
      (let answer
        (function (key prompt instructions)
          (if booked (append "Already booked for " (format--time proposal) " with Dan and Alice.")
              (not proposal)
              (with (slots (scenarios/office/find--time session parent)
                      label (turn key (append prompt " Scheduler found these shared openings: " (to-text slots))
                              "Use no tools. For a request to find a time with Dan and Alice, return just the shared slot label. Otherwise return wait.")
                      slot (first (bel/some (function (time) (= label (to-text time))) slots)))
                (if slot
                    (do (set proposal (record/with scenarios/office/availability-query 'start slot 'guests '(dan alice)))
                        (append (format--time proposal) " works for both. Shall I book 30 minutes?"))
                    "I haven’t proposed a time. Ask me to find a time with Dan and Alice."))
              (let choice (turn key prompt
                   "Use no tools. Classify Randall's latest message about the proposed meeting. Return exactly scheduler for an explicit request to have Scheduler book it, book for direct confirmation such as Book it, or wait for changes, questions or uncertainty.")
                (if (not (contains? '("book" "scheduler") choice)) "I’ll leave the time open."
                    (with (delegated (= choice "scheduler")
                            result (if delegated
                                     (scenarios/office/delegate--booking session parent proposal)
                                     (let slots (scenarios/office/find--time session parent)
                                       (if (contains? slots (record/get proposal 'start))
                                           (record/get (scenarios/office/book--meeting session parent proposal
                                                         '(reserve) (to-text parent)) 'result)
                                           (record/create 'reason 'unavailable 'openings slots)))))
                      (if (= proposal result)
                          (do (set booked t)
                              (append (if delegated "Scheduler booked " "Booked ")
                                      (format--time result) " with Dan and Alice for 30 minutes."))
                          (identical? 'unavailable (record/get result 'reason))
                          (let next (first (record/get result 'openings))
                            (set proposal (if next (record/with proposal 'start next)))
                            (if proposal
                                (append "That time is no longer available. " (format--time proposal)
                                        " now works for both. Should I book it?")
                                "There are no shared openings left. Nothing was booked."))
                          delegated "I couldn’t authorize Scheduler to book this meeting. Nothing was booked."
                          (identical? 'permission-denied (record/get result 'reason))
                          "I can see the opening, but I don’t have permission to book on your calendar."
                          "The calendar didn’t confirm the booking."))))))
        (cwr/generate--model-response answer 'chief session parent
          (record/get input 'source_message_ref) (record/get input 'conversation_ref)
          nil '(respond) '(reply) (function (stage) nil))))))
```

## Open the conversation

Randall and Chief share a conversation. Each fresh graph gets its own
handler and grants. The calendars keep their original software integrations.

```rbel code=chat-open
(define-function office/open--chat (turn (optional reserve t) (optional delegate nil) (optional base scenarios/office/scheduler-pack))
  (with (assistant (cwp/define--coworker
            (record/create 'ref 'chief 'actions (record/create 'respond_to--message cwp/respond-to-message-action)
              'integrations '((chief-ai model provider)) 'default_integration 'chief-ai))
          pack (cwp/define--pack
            (record/with base
              'coworkers (map (record/get base 'coworkers)
                           (function (who) (if (identical? 'chief (record/get who 'ref)) assistant who)))
              'capabilities (append (record/get base 'capabilities)
                              '(create--conversation send-message respond_to--message reply_to--message))
              'resources '((conversations
                             ((data ((action create--conversation)
                                     (participants ((cwp/ref randall) (cwp/ref chief)))
                                     (inboxes (((cwp/ref chief) (cwr/resource inbox))))))
                              (readers (randall))))
                           (inbox ((data ((items nil))) (readers (chief)))))))
          week (scenarios/office/configure--scheduler delegate)
          setup (record/with week
                  'grants (append '((talk randall (create--conversation send-message respond_to--message))
                                    (reply chief (reply_to--message)))
                            (filter (record/get week 'grants)
                                  (function (grant) (or reserve (not (identical? (first grant) 'reserve))))))
                  'execution_grants (prepend (record/get week 'execution_grants) '((chief chief-ai) (respond))))
          graph (cwr/create--graph pack 'randall setup
                  (list '(rbel-session session nil)
                        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
                        (list 'model 'provider (create--provider turn))))
          randall-session (cwr/open--session graph 'randall)
          thread (cwr/create--conversation randall-session (cwr/get--graph-resource-ref graph 'conversations)))
    (list randall-session thread)))
(export office/open--chat)
(define-function office/start--chat (model (optional reserve t) (optional delegate nil))
  (scenarios/office/open--chat (function (key prompt instructions)
               (codex-app-server/model-turn key prompt instructions model)) reserve delegate))
(export office/start--chat)
(define-function office/send--message ((randall-session thread) text) (cwr/send--prompt randall-session thread text))
(export office/send--message)
```

## Follow the work through the graph

The demo host uses Scheduler’s session to inspect its calendar calls
and Chief’s session to follow each task to Randall’s message. These
details include private availability. Randall’s own session can read
the conversation and issued grant but has no extra permission to read
the guest calendar exchanges.

```rbel code=chat-review
(define-function describe--call (chief-session scheduler-session entry)
  (with (action (first (first entry))
          ref (third entry)
          caller-session (if (identical? (second (first entry)) 'scheduler) scheduler-session chief-session)
          work (cwr/read--resource caller-session ref)
          parent (cwr/read--resource chief-session (record/get work 'parent_invocation_ref))
          response (if (record/get parent 'source_message_ref) parent
                       (cwr/read--resource chief-session (record/get parent 'parent_invocation_ref)))
          source (cwr/read--resource chief-session (record/get response 'source_message_ref))
          outcome (cwr/read--resource caller-session (record/get work 'final_outcome_ref))
          grants (record/get work 'requested_grant_refs)
          row (record/create 'message (record/get source 'text)
                             'caller (record/get work 'caller_ref)
                             'target (record/get work 'target_ref)
                             'action action 'grants grants
                             'result (record/get outcome 'result)))
    (if (pair? (first grants))
        (record/with row 'invocation ref 'grant (cwr/read--resource chief-session (first grants)))
        row)))

(define-function office/review--chat ((randall-session thread))
  (with (graph (second (cwr/resolve--session randall-session))
          chief-session (cwr/open--session graph 'chief)
          scheduler-session (scenarios/office/open--scheduler-session chief-session)
          requests (third (cwr/get--graph-state graph))
          calls (filter requests
                      (function (entry)
                        (contains? '(check--availability arrange--booking book--meeting) (first (first entry))))))
    (map (reverse calls) (function (entry) (describe--call chief-session scheduler-session entry)))))
(export office/review--chat)
```

Run the [offline conversation checks](chief-chat-check.rbel.md) with
`./coworkers/bin/rbel areas/cwr/scenarios/office/chief-chat-check.rbel.md`.
They cover a pause, confirmation, repeated confirmation and both kinds
of denial.
