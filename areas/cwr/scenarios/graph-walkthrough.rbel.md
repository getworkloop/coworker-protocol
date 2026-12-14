# Anatomy of a coworker graph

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

## Who asks whom?

In [Coworker Protocol](../../cwp/cwp.rbel.md), a piece of software can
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
the calendars locally. [Run the example](#run-the-example) to follow the
eight checks.

The [Coworker Runtime](../runtime.rbel.md) keeps track of requests.
Its software adapter runs the functions that answer for the calendars.

RBel uses Lisp’s convention for function calls. The opening parenthesis
comes before the function name, so `load("file")` becomes `(load "file")`.
The first call loads the runtime and the second loads the adapter.

```rbel code=graph-walkthrough-setup
(namespace office)
(load "../runtime.rbel.md")
(load "../adapters/software.rbel.md")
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

Use [`cwp/define--action-contract`](../../cwp/cwp.rbel.md#cwp-action) to
name the capability and supply the two checks. We’ll use `def`
for functions that only this document needs. Later walkthroughs can
reuse the definitions we share under `office/`.

To check Chief’s answer, we’ll define a **predicate**, a function that
answers a yes-or-no question. The question mark
at the end of a name signals a predicate. Read `(record? value)`
as “Is this value a record?” If it is, `meeting?` checks the meeting fields.
For example, `(record/get value 'minutes)` reads the duration so
`meeting?` can check that it’s greater than zero.

```rbel code=graph-walkthrough-meeting
(def meeting? (value)
  (and (record? value)
       (record/get value 'start) (symbol (record/get value 'start))
       (< 0 (record/get value 'minutes))
       (record/get value 'week) (symbol (record/get value 'week))
       (record/get value 'guests) (cwp/names? (record/get value 'guests))))
```

Chief’s contract uses `schedule` for permission to request the action
and `meeting?` to check the answer.

```rbel code=graph-walkthrough-assistant
(set assistant
  (cwp/define--coworker
    (record/create
      'ref 'chief
      'integrations '((chief-repl rbel-session session))
      'default_integration 'chief-repl
      'actions (record/create
        'schedule--meeting
        (cwp/define--action-contract 'schedule
          (fn (input) (and (record? input) (record/get input 'source_message_ref)))
          (fn (input answer) (meeting? answer)))))))
(export assistant)
```

### The calendars

Each calendar offers one action. A software integration connects
that action to the function that performs it.

```rbel code=graph-walkthrough-calendars
(def define--calendar (name route action contract handler)
  (cwp/define--coworker
    (record/create
      'ref name
      'actions (record/create action contract)
      'integrations (list (list route 'cwr/adapters/software 'action))
      'default_integration route
      'action_bindings (list (list route action handler)))))
```

The guest calendars list half-hour openings for next week. Both accept
the same query and return a list of distinct times. Each gets its own
openings when we set up the week. In `define--availability-calendar`,
the double hyphen separates the verb `define` from its object,
`availability-calendar`.

```rbel code=graph-walkthrough-free
(def define--availability-calendar (name route slots)
  (define--calendar name route 'check--availability
    (cwp/define--action-contract 'availability
      (fn (query) (= query '((minutes 30) (week next))))
      (fn (query answer) (cwp/names? answer)))
    (fn (session work input) slots)))
```

Randall’s calendar accepts a meeting and confirms the same details.
The runtime records that confirmation as the booking result.

```rbel code=graph-walkthrough-booking-calendar
(set booking-calendar
  (define--calendar 'randall-calendar 'booking-app 'book--meeting
    (cwp/define--action-contract 'book meeting? (fn (meeting answer) (= meeting answer)))
    (fn (session work meeting) meeting)))
```

## Build the graph

A **pack** brings the coworkers together. For this week we supply Dan’s
and Alice’s openings and store Randall’s message where he and Chief can
read it. We also include a helper to see what happens when someone else
tries to book with Chief’s permission.

```rbel code=graph-walkthrough-pack
(set pack
  (cwp/define--pack
    (record/create
      'ref 'office
      'parameters nil
      'resources '((message ((readers (randall chief))
                             (data ((author randall)
                                    (text "Book 30 minutes with Dan and Alice next week."))))))
      'capabilities '(read-resource schedule availability book execute--invocation complete--invocation)
      'coworkers
        (list randall office/assistant
              (define--availability-calendar 'dan 'dan-app '(monday-9 tuesday-10))
              (define--availability-calendar 'alice 'alice-app '(tuesday-10 friday-3))
              booking-calendar
              (cwp/define--coworker
                (record/create
                  'ref 'helper
                  'integrations '((helper-repl rbel-session session))
                  'default_integration 'helper-repl))))))
(export pack)
```

### Who has permission?

Randall owns the graph. A **grant** gives a specific coworker permission
to exercise a capability. Randall can ask Chief to schedule a meeting
under `ask`. Chief already holds `check` for availability and `reserve`
for booking. Each calendar has permission to receive and complete its
own work.

```rbel code=graph-walkthrough-graph
(set setup
  '((ref week) (runtime_ref local) (owner_ref randall) (parameters nil)
      (grants ((ask randall (schedule read-resource)) (inspect helper (read-resource))
               (respond chief (execute--invocation complete--invocation read-resource))
               (check chief (availability)) (reserve chief (book))
               (dan-run dan (execute--invocation complete--invocation))
               (alice-run alice (execute--invocation complete--invocation))
               (calendar-run randall-calendar (execute--invocation complete--invocation))))
      (execution_grants (((dan dan-app) (dan-run)) ((alice alice-app) (alice-run))
                         ((randall-calendar booking-app) (calendar-run))))))
(export setup)
(set graph
  (cwr/create--graph office/pack office/setup
    (list '(rbel-session session nil)
          (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))))
```

The runtime opens a **session** for Randall through `randall-repl` and
another for Chief through `chief-repl`. Each session identifies the
coworker making a request. We’ll use
`inspect--record` to read records as Chief and `review--record` to read
them as Randall. That lets us compare what each can see afterward.

```rbel code=graph-walkthrough-sessions
(def open--session (actor route) (cwr/open--session 'local graph actor route))
(set owner (open--session 'randall 'randall-repl))
(set chief-session (open--session 'chief 'chief-repl))
(def read--resource (session ref grants)
  (record/get (cwr/read--resource session ref 'latest grants) 'data))
(export read--resource)
(def inspect--record (ref) (office/read--resource chief-session ref '(respond)))
(def review--record (ref) (office/read--resource owner ref '(ask)))
```

## Randall asks Chief to schedule the meeting

The graph now has everything Chief needs to start work. Our first
check follows Randall’s message from his session to Chief’s.

Each check calls `office/check--result` with a name, an actual result, and an
expected result. A match returns the check’s name. A mismatch stops
the run and reports the name and the unexpected value.

```rbel code=graph-walkthrough-expect
(def check--result (name actual expected)
  (if (= actual expected) name (err (list name actual))))
(export check--result)
```

Randall uses his `ask` grant to request `schedule--meeting`. The runtime
records this particular request as an **invocation**. Chief receives
it and follows the reference back to Randall’s original words.

Both coworkers can find the message reference in the invocation’s
`input` field. Chief uses it to read the request now. Randall will
use it later to review the work.

`pipe` passes each result to the next call as its first argument.
Starting with the invocation, the first `record/get` reads the input.
The second reads the message reference from that input.

```rbel code=graph-walkthrough-receive
(def get--message-ref (invocation)
  (pipe invocation
    (record/get 'input)
    (record/get 'source_message_ref)))

(set input
  (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message)))
(set scheduling-request
  (cwr/request--invocation owner 'chief 'schedule--meeting
    (record/create 'request_id "sync" 'input input) '(ask)))

(office/check--result 'graph-walkthrough-receive
  (pipe (cwr/receive--invocation chief-session scheduling-request '(respond))
    (get--message-ref)
    (inspect--record)
    (record/get 'text))
  '"Book 30 minutes with Dan and Alice next week.")
```

## Find a time Dan and Alice share

Chief links each calendar request to Randall’s invocation. That link
tells us which job the request belongs to. Each calendar still needs
its own permission to receive the work and return an answer.

```rbel code=graph-walkthrough-children
(def request--action (target action key input grants)
  (cwr/request--invocation chief-session target action
    (record/create 'request_id key 'input input
                   'parent_invocation_ref scheduling-request) grants))

(def run--action (work actor route grant)
  (let outcome (cwr/run--invocation (open--session actor route) work (list grant))
    (record/get (inspect--record outcome) 'result)))
```

Randall asked for half an hour next week. Chief sends that query to
both calendars with the `check` grant.

```rbel code=graph-walkthrough-availability
(set query (record/create 'minutes 30 'week 'next))
(export query)
(set dan-request
  (request--action 'dan 'check--availability "dan" office/query '(check)))
(set alice-request
  (request--action 'alice 'check--availability "alice" office/query '(check)))
```

Each calendar returns its openings. `common` keeps the times that appear
in both replies. Dan and Alice share just one opening, Tuesday at 10.

```rbel code=graph-walkthrough-replies
(set dans-openings
  (run--action dan-request 'dan 'dan-app 'dan-run))
(set alices-openings
  (run--action alice-request 'alice 'alice-app 'alice-run))
(set shared-openings
  (common dans-openings alices-openings))

(office/check--result 'graph-walkthrough-overlap
  shared-openings
  '(tuesday-10))
```

## Book the meeting

The query already specifies the duration and week. Chief adds the
shared opening and the two guests. `record/with` returns a new meeting
record and leaves the query unchanged.

```rbel code=graph-walkthrough-choice
(set meeting
  (record/with office/query
    'start (first shared-openings)
    'guests '(dan alice)))
```

Chief presents `reserve` to book the meeting on Randall’s calendar.
The booking record links back to Randall’s request. It identifies Chief
as the caller and records the grant Chief presented.

```rbel code=graph-walkthrough-book
(set booking-request
  (request--action 'randall-calendar 'book--meeting "book" meeting '(reserve)))
(set confirmation
  (run--action booking-request 'randall-calendar 'booking-app 'calendar-run))
(office/check--result 'graph-walkthrough-book
  (let record (inspect--record booking-request)
    (list (= scheduling-request (record/get record 'parent_invocation_ref))
          (record/get record 'caller_ref)
          (record/get record 'requested_grant_refs)
          (record/get confirmation 'start)))
  '(t chief (reserve) tuesday-10))
```

Chief returns the confirmed meeting to Randall. That completes the
original scheduling request.

```rbel code=graph-walkthrough-complete
(office/check--result 'graph-walkthrough-complete
  (record/get (cwr/submit--result chief-session scheduling-request
               (record/create 'submission_id "booked" 'result confirmation) '(respond)) 'complete)
  't)
```

## What can Randall verify?

Randall can read his message and the confirmation for Tuesday at 10.
The grant he sees on his request is `ask`. It explains why he could
ask Chief to schedule the meeting. To see `reserve`, he’d need to
read Chief’s separate request to the calendar.

```rbel code=graph-walkthrough-review
(office/check--result 'graph-walkthrough-review
  (let record (review--record scheduling-request)
    (list (pipe record
            (get--message-ref)
            (review--record)
            (record/get 'author))
          (record/get record 'requested_grant_refs)
          (pipe record
            (record/get 'final_outcome_ref)
            (review--record)
            (record/get 'result))))
  '(randall (ask) ((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))))
```

Even with the exact references, Randall can’t read either availability
exchange or the successful booking exchange. Chief can read all three.
The access check compares the runtime’s checkpoint before and after
those reads to confirm that reviewing the work leaves the graph unchanged.

```rbel code=graph-walkthrough-access
(office/check--result 'graph-walkthrough-access
  (let before (first (cwr/get--graph-state graph))
    (and (all (fn (work)
                (let record (inspect--record work)
                  (let reply (record/get record 'final_outcome_ref)
                    (and (= scheduling-request (record/get record 'parent_invocation_ref))
                         (inspect--record reply)
                         (no (safe (list (review--record work))))
                         (no (safe (list (review--record reply))))))))
              (list dan-request alice-request booking-request))
         (= before (first (cwr/get--graph-state graph)))))
  't)
```

## What would stop the booking?

Randall’s request is complete. For two independent attempts, we’ll keep
the meeting details the same and change who calls or which grant they
present. Neither attempt belongs to the completed request.

### Chief presents the availability grant

Chief tries to book with the same grant that worked for both lookups.
The runtime returns `permission-denied` and leaves the executor empty
(`nil`). It stops before assigning the work to Randall’s calendar,
even though Chief also holds a grant that would have worked.

```rbel code=graph-walkthrough-denial
(office/check--result 'graph-walkthrough-denial
  (let denied
       (cwr/request--invocation chief-session 'randall-calendar 'book--meeting
         (record/create 'request_id "check-only" 'input meeting) '(check))
      (list (record/get (inspect--record denied) 'executor_ref)
            (record/get (inspect--record (cwr/await--outcome chief-session denied)) 'result)))
  '(nil ((reason permission-denied))))
```

### The helper presents Chief’s booking grant

The helper knows the meeting details and the name of the right grant.
The runtime checks the helper’s session and denies the request. Giving
the helper booking authority would require a grant of its own. This graph gives
Chief no delegation authority. [Who books the meeting?](delegation.rbel.md)
shows how Chief can issue a limited grant when authorized.

```rbel code=graph-walkthrough-helper
(office/check--result 'graph-walkthrough-helper
  (let helper (open--session 'helper 'helper-repl)
    (let work (cwr/request--invocation helper 'randall-calendar 'book--meeting
                 (record/create 'request_id "helper" 'input meeting) '(reserve))
      (record/get (office/read--resource helper (cwr/await--outcome helper work) '(inspect)) 'result)))
  '((reason permission-denied)))
```

## What if Randall had only asked for options?

Chief would still hold `reserve`. The runtime checks whether Chief can
book. It leaves the meaning of Randall’s words to Chief. This script
chooses each action in advance, so it never tests how an AI interprets
the message.

A system that promises to keep a search from sending invitations needs
to enforce that limit even when Chief presents a valid booking grant.
Changing the wording of Randall’s message alone leaves that grant intact.

## Run the example

The `rbel` command reads the file and runs the blocks marked `rbel code`
in order. It skips the prose and the shell command itself.

To try it, run this command from the repository root in the
[development shell](../../../README.md).

```sh
./coworkers/bin/rbel areas/cwr/scenarios/graph-walkthrough.rbel.md
```

The two `load` calls each print `nil`. A successful run then prints the
names of all eight checks, from `graph-walkthrough-receive` to `graph-walkthrough-helper`.

[Let Codex play Chief](chief.rbel.md) to see how a model chooses which
calendar to ask first and which opening to book.

```rbel code=dotted-template
(office/check--result 'preserve-dotted-data
  (cwr/expand--template '((data (lit . x))) nil nil) '((data (lit . x))))
```
