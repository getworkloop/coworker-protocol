# One calendar, four integrations

Run `(require "areas/cwr/scenarios/meeting.rbel.md")` in an RBel example
fence from the repository root. This runs the [CWP scheduling example](../../cwp/cwp.rbel.md)
and reuses its calendar, organizer, contract and grants. The checks use
scripted model replies. The optional live calls at the end use the same
fictional week.

```rbel code
(namespace nil)
```

```rbel example=calendar-setup
(require "~@/areas/cwp/cwp.rbel.md")
=> nil
```

## Give the calendar two more ways to answer

The calendar already has a person and a software handler. Register two
providers on that same coworker. All four receive the same execution and
completion grant. The organizer can still only ask for times and read results.

```rbel code=calendar-pack
(define-function schedule/pack ()
  (let calendar
       (cwp/define--coworker
         (put 'integrations
           (list (append (record/get meeting/calendar 'integrations)
                         '((codex codex-model provider) (apple apple-model provider))))
           meeting/calendar))
    (cwp/define--pack
      (put 'coworkers (list (list meeting/organizer calendar)) meeting/pack))))
```

The provider receives the two available slots and the requested duration.
It chooses a day. Only a known choice that fits the request becomes an
answer. The runtime checks the result against the calendar contract just
as it would for a person.

```rbel code=calendar-provider
(define-function schedule/provider (turn)
  (function (session invocation action input contract)
    (if (not (identical? action 'find--time)) (error 'unexpected-calendar-action))
    (with (minutes (record/get input 'minutes)
            choice (turn (to-text invocation)
                     (append "Find a meeting time for " (to-text minutes)
                             " minutes. Monday at 6 pm has 60 free minutes. Tuesday at 10 am has 30. Prefer daytime.")
                     "Choose a slot long enough for the meeting. Use only these facts and no tools. Return exactly one word, Monday or Tuesday.")
            start (if (contains? '("Monday" "Monday." "Monday 6 pm" "Monday at 6 pm" "Monday at 6 pm.") choice)
                        "Monday 6 pm"
                      (and (= minutes 30)
                           (contains? '("Tuesday" "Tuesday." "Tuesday 10 am" "Tuesday at 10 am" "Tuesday at 10 am.") choice))
                        "Tuesday 10 am"
                      (error 'invalid-calendar-choice)))
      (list (list 'start start) (list 'minutes minutes)))))
```

The host supplies the two model functions when opening the graph. Opening
the graph makes no model requests.

```rbel code=calendar-graph
(define-function schedule/open (codex-turn apple-turn)
  (cwr/create--graph (schedule/pack) 'organizer
    (list '(ref week) '(runtime_ref local) '(parameters nil)
          (list 'grants meeting/grants)
          (list 'execution_grants
            (map '(by-hand automatic codex apple) (function (route) (list (list 'calendar route) '(search))))))
    (list '(rbel-session session nil)
          (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
          (list 'codex-model 'provider (schedule/provider codex-turn))
          (list 'apple-model 'provider (schedule/provider apple-turn)))))
```

## Ask for half an hour

Each new request needs a distinct ID. The action, input and caller's
authority stay the same. Reusing an ID with a different route would
change a request the runtime already recorded.

```rbel code=calendar-request
(define-function schedule/ask (caller route request-id)
  (cwr/request--invocation caller 'calendar 'find--time
    (list (list 'request_id request-id)
          (list 'required_execution_integration_ref route)
          (list 'input (record/get meeting/request 'input))) '(ask)))

(define-function schedule/result (caller work)
  (record/get (cwr/read--resource caller (cwr/await--outcome caller work)) 'result))
```

The scripted providers choose different valid times so we can see which
one answered. Start by assigning the request to the person.

```rbel example=person-request
(do (set schedule/graph
      (schedule/open (fn (key prompt instructions) "Monday")
                     (fn (key prompt instructions) "Tuesday")))
    (set schedule/organizer-session (cwr/open--session schedule/graph 'organizer))
    (set schedule/work (schedule/ask schedule/organizer-session 'by-hand "manual"))
    (record/get (cwr/read--resource schedule/organizer-session schedule/work) 'state))
=> pending
```

A software session for the same calendar cannot take the person's work.

```rbel example=wrong-session
(safe (list (cwr/receive--invocation
              (cwr/open--session schedule/graph 'calendar 'automatic)
              schedule/work '(search))))
=> nil
```

## Answer by hand

In the calendar's session, receive the request to see how long the meeting
needs to be. You can pause here in the REPL while you check the week.

```rbel example=receive-by-hand
(do (set schedule/calendar-session (cwr/open--session schedule/graph 'calendar 'by-hand))
    (record/get (cwr/receive--invocation schedule/calendar-session schedule/work '(search)) 'input))
=> ((minutes 30))
```

Suppose you choose Tuesday. Submit your answer, then read it from the
organizer's session.

```rbel example=answer-by-hand
(do (cwr/submit--result schedule/calendar-session schedule/work
      '((submission_id "manual-answer") (result ((start "Tuesday 10 am") (minutes 30))))
      '(search))
    (schedule/result schedule/organizer-session schedule/work))
=> ((start "Tuesday 10 am") (minutes 30))
```

## Run an automated integration

The runtime receives and submits on behalf of the selected handler.
Check the recorded selection before running it. The organizer reads
the result in exactly the same way.

```rbel code=run-calendar
(define-function schedule/run (graph caller route request-id)
  (let work (schedule/ask caller route request-id)
    (if (not (identical? route (record/get (cwr/read--resource caller work) 'execution_integration_ref)))
        (error 'unexpected-calendar-route))
    (cwr/run--invocation (cwr/open--session graph 'calendar route) work '(search))
    (schedule/result caller work)))
```

```rbel example=three-automated-answers
(schedule/run schedule/graph schedule/organizer-session 'automatic "software")
=> ((start "Tuesday 10 am") (minutes 30))

(schedule/run schedule/graph schedule/organizer-session 'codex "scripted-codex")
=> ((start "Monday 6 pm") (minutes 30))

(schedule/run schedule/graph schedule/organizer-session 'apple "scripted-apple")
=> ((start "Tuesday 10 am") (minutes 30))
```

The organizer's own integration belongs to a different coworker.
Requiring it for the calendar fails before anyone performs the search.

```rbel example=unavailable-calendar-route
(schedule/result schedule/organizer-session (schedule/ask schedule/organizer-session 'desk "wrong-owner"))
=> ((reason integration-unavailable))
```

## Try the live providers

Use a signed-in Codex CLI and the [Apple host](../../../experiments/apple-model-host/README.md)
on a supported Mac. Set `RBEL_APPLE_HOST` to the built executable before
starting the REPL. After the checks above, paste these forms in the REPL
to open a graph with the real model functions. Each call sends only the
sample availability, duration and instructions to its provider.

```lisp
(require "areas/cwr/adapters/codex-model.rbel.md")
(require "experiments/apple-model-host/apple.rbel.md")
(def schedule/codex (key prompt instructions)
  (codex-app-server/model-turn key prompt instructions "gpt-6.1-terra"))
(set schedule/live (schedule/open schedule/codex apple/turn))
(set schedule/organizer (cwr/open--session schedule/live 'organizer))
(schedule/run schedule/live schedule/organizer 'apple "local")
(apple/shutdown)
(schedule/run schedule/live schedule/organizer 'codex "remote")
```

Select a Codex model available to your account or omit the model argument
to use the configured default. Each call asks for a suggestion. A failed provider or an unrecognized
answer yields `((reason executor-failed))`. Use a fresh request ID to
try again. No call creates or changes an appointment.
