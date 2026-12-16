# Build the office pack

Let’s use a scheduling request to illustrate how a coworker graph works.

## The scheduling problem

Randall sends Chief, his assistant, a message.

> Book 30 minutes with Dan and Alice next week.

Randall has left the choice of time to Chief. Dan and Alice each have
two half-hour openings next week.

| Guest | First opening | Second opening |
| --- | --- | --- |
| Dan | Monday at 9 | Tuesday at 10 |
| Alice | Tuesday at 10 | Friday at 3 |

Tuesday at 10 works for both guests. Chief needs to discover that
overlap and book the meeting on Randall’s calendar.

## One pack, many offices

A **pack** describes the coworkers, the actions they offer and the
resources they start with. A **graph** is an instance of a pack. Imagine
two offices using the same scheduling software. Each has its own
permissions and history. Booking a meeting in one office leaves the
other office’s graph unchanged.

The host creates this graph and names Randall as its owner. Ownership
lets Randall administer the graph. To read a calendar exchange, even
Randall needs a read grant and access to that particular exchange.

## Who asks whom?

In [Coworker Protocol](../../../cwp/cwp.rbel.md), a piece of software can
be a coworker. Here, each calendar answers requests of its own.

| Caller | Coworker receiving the request | Request |
| --- | --- | --- |
| Randall | Chief | Schedule the meeting. |
| Chief | Dan’s calendar | When is Dan free? |
| Chief | Alice’s calendar | When is Alice free? |
| Chief | Randall’s calendar | Book Tuesday at 10. |

Chief plays two roles. While answering Randall’s request, Chief becomes
the caller in three more exchanges.
The graph links those requests to the one that started the work.

## Define the coworkers

The RBel blocks in this Markdown file form a single program. It simulates
the calendars locally. [Run the next chapter](graph-walkthrough.rbel.md#run-the-example) to follow the
checks.

The [Coworker Runtime](../../runtime.rbel.md) keeps track of requests.
Its software adapter runs the functions that answer for the calendars.

RBel uses Lisp’s convention for function calls. The opening parenthesis
comes before the function name, so `require("file")` becomes `(require "file")`.
The first call loads the runtime and the second loads the adapter.

```rbel code=graph-walkthrough-setup
(namespace scenarios)
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwr/adapters/software.rbel.md")
```

### Randall and Chief

Randall interacts with the graph through RBel’s interactive prompt,
the REPL. An **integration** names the connection a coworker uses to
participate in the graph. We’ll call Randall’s integration `randall-repl`.

`set` gives a value a name for the rest of this document. A
**record** groups named fields. `record/create` pairs each field name
with the value that follows it. In `'ref 'randall`, the quotes tell RBel
to use the names themselves. A quote before a list does the same for
the whole list.

```rbel code=graph-walkthrough-randall
(set randall
  (cwp/define--coworker
    (record/create
      'ref 'randall
      'integrations '((randall-repl rbel-session session))
      'default_integration 'randall-repl)))
```

Chief has its own REPL integration, `chief-repl`. Chief offers an action
that other coworkers can request, `schedule--meeting`. Its **contract**
names the capability a caller needs and checks the input and the answer.

The input points to a message. A successful answer describes a meeting
with a start time, duration, week, and guests. The contract leaves the choice of time to Chief.

Use [`cwp/define--action-contract`](../../../cwp/cwp.rbel.md#cwp-action) to
name the capability and supply the two checks. We’ll use `def`
for functions that only this document needs. Later walkthroughs can
reuse the definitions we share under `scenarios/office/`.

To check Chief’s answer, we’ll define a **predicate**, a function that
answers a yes-or-no question. The question mark
at the end of a name signals a predicate. Read `(record? value)`
as “Is this value a record?” If it is, `meeting?` checks the meeting fields.
For example, `(record/get value 'minutes)` reads the duration so
`meeting?` can check that it’s greater than zero.

```rbel code=graph-walkthrough-meeting
(define-function meeting? (value)
  (and (record? value)
       (record/get value 'start) (symbol? (record/get value 'start))
       (< 0 (record/get value 'minutes))
       (record/get value 'week) (symbol? (record/get value 'week))
       (record/get value 'guests) (cwp/names? (record/get value 'guests))))
```

Chief’s contract uses `schedule` for permission to request the action
and `meeting?` to check the answer.

```rbel code=graph-walkthrough-assistant
(set office/chief
  (cwp/define--coworker
    (record/create
      'ref 'chief
      'integrations '((chief-repl rbel-session session))
      'default_integration 'chief-repl
      'actions (record/create
        'schedule--meeting
        (cwp/define--action-contract 'schedule
          (function (input) (and (record? input) (record/get input 'source_message_ref)))
          (function (input answer) (meeting? answer)))))))
(export office/chief)
```

### The calendars

Each calendar offers one action. A software integration connects
that action to the function that performs it.

```rbel code=graph-walkthrough-calendars
(define-function define--calendar (calendar-ref integration action contract handler)
  (cwp/define--coworker
    (record/create
      'ref calendar-ref
      'actions (record/create action contract)
      'integrations (list (list integration 'cwr/adapters/software 'action))
      'default_integration integration
      'action_bindings (list (list integration action handler)))))
```

The guest calendars list half-hour openings for next week. Both accept
the same query and return a list of distinct times. Each gets its own
openings when we set up the week. In `define--availability-calendar`,
the double hyphen separates the verb `define` from its object,
`availability-calendar`.

```rbel code=define-availability-calendars
(define-function define--availability-calendar (calendar-ref integration slots)
  (define--calendar calendar-ref integration 'check--availability
    (cwp/define--action-contract 'availability
      (function (query) (= query '((minutes 30) (week next))))
      (function (query answer) (cwp/names? answer)))
    (function (session work input) slots)))
```

Randall’s calendar accepts a meeting and confirms the same details.
The runtime records that confirmation as the booking result.

```rbel code=graph-walkthrough-booking-calendar
(set booking-calendar
  (define--calendar 'randall-calendar 'booking-app 'book--meeting
    (cwp/define--action-contract 'book meeting? (function (meeting answer) (= meeting answer)))
    (function (session work meeting) meeting)))
```

## Build the graph

A **pack** brings the coworkers together. For this week we supply Dan’s
and Alice’s openings and store Randall’s message where he and Chief can
read it. We also include a helper to see what happens when someone else
tries to book with Chief’s permission.

```rbel code=graph-walkthrough-pack
(set office/pack
  (cwp/define--pack
    (record/create
      'ref 'office
      'parameters nil
      'resources '((message ((readers (randall chief))
                             (data ((author randall)
                                    (text "Book 30 minutes with Dan and Alice next week."))))))
      'capabilities '(read-resource schedule availability book execute--invocation complete--invocation)
      'coworkers
        (list randall scenarios/office/chief
              (define--availability-calendar 'dan 'dan-app '(monday-9 tuesday-10))
              (define--availability-calendar 'alice 'alice-app '(tuesday-10 friday-3))
              booking-calendar
              (cwp/define--coworker
                (record/create
                  'ref 'helper
                  'integrations '((helper-repl rbel-session session))
                  'default_integration 'helper-repl))))))
(export office/pack)
```

### Who has permission?

Randall owns the graph. A **grant** gives a specific coworker permission
to exercise a capability. Randall can ask Chief to schedule a meeting
under `ask`. Chief already holds `check` for availability and `reserve`
for booking. Each calendar has permission to receive and complete its
own work.

```rbel code=graph-walkthrough-graph
(set office/setup
  '((ref week) (runtime_ref local) (parameters nil)
      (grants ((ask randall (schedule read-resource)) (inspect helper (read-resource))
               (respond chief (execute--invocation complete--invocation read-resource))
               (check chief (availability)) (reserve chief (book))
               (dan-run dan (execute--invocation complete--invocation))
               (alice-run alice (execute--invocation complete--invocation))
               (calendar-run randall-calendar (execute--invocation complete--invocation))))
      (execution_grants (((dan dan-app) (dan-run)) ((alice alice-app) (alice-run))
                         ((randall-calendar booking-app) (calendar-run))))))
(export office/setup)
(set office/adapters
  (list '(rbel-session session nil)
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
(export office/adapters)
(set office/availability-query (record/create 'minutes 30 'week 'next))
(export office/availability-query)
```

## Check the results

```rbel code=graph-walkthrough-expect
(define-function office/check--result (name actual expected)
  (if (= actual expected) name (error (list name actual))))
(export office/check--result)
```

Loading this chapter defines the team, grants, query and checks. Each
later chapter can create a fresh office without replaying an earlier
request. [Create two offices](graph-walkthrough.rbel.md) to try it.
