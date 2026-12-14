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
(namespace nil)
(load "../runtime.rbel.md")
(load "../adapters/software.rbel.md")
```

### Randall and Chief

Randall interacts with the graph through RBel’s interactive prompt,
the REPL. An **integration** names the connection a coworker uses to
participate in the graph. We’ll call Randall’s integration `randall-repl`.

A **record** groups named fields. `record/create` pairs each field name
with the value that follows it. In `'ref 'randall`, the quotes tell RBel
to use the names themselves. A quote before a list does the same for
the whole list.

```rbel code=graph-walkthrough-randall
(set graph-walkthrough/randall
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

The contract is another record. Its first field names the capability.
The other two hold the functions that check the request and the answer.

```rbel code=graph-walkthrough-contract
(def graph-walkthrough/contract (cap accepts answers)
  (record/create
    'capability cap
    'input_valid accepts
    'output_valid answers))
```

To check Chief’s answer, we’ll define a **predicate**, a function that
answers a yes-or-no question. The question mark
at the end of a name signals a predicate. Read `(record? value)`
as “Is this value a record?” If it is, `meeting?` checks the meeting fields.
For example, `(record/get value 'minutes)` reads the duration so
`meeting?` can check that it’s greater than zero.

```rbel code=graph-walkthrough-meeting
(def graph-walkthrough/meeting? (value)
  (and (record? value)
       (record/get value 'start) (symbol (record/get value 'start))
       (< 0 (record/get value 'minutes))
       (record/get value 'week) (symbol (record/get value 'week))
       (record/get value 'guests) (cwp/names? (record/get value 'guests))))
```

Chief’s contract uses `schedule` for permission to request the action
and `graph-walkthrough/meeting?` to check the answer.

```rbel code=graph-walkthrough-assistant
(set graph-walkthrough/assistant
  (cwp/define--coworker
    (record/create
      'ref 'chief
      'integrations '((chief-repl rbel-session session))
      'default_integration 'chief-repl
      'actions (record/create
        'schedule--meeting
        (graph-walkthrough/contract 'schedule
          (fn (input) (and (record? input) (record/get input 'source_message_ref)))
          (fn (input answer) (graph-walkthrough/meeting? answer)))))))
```

### The calendars

Each calendar offers one action. A software integration connects
that action to the function that performs it.

```rbel code=graph-walkthrough-calendars
(def graph-walkthrough/calendar (name route action contract handler)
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
openings when we set up the week.

```rbel code=graph-walkthrough-free
(def graph-walkthrough/free (name route slots)
  (graph-walkthrough/calendar name route 'check--availability
    (graph-walkthrough/contract 'availability
      (fn (query) (= query '((minutes 30) (week next))))
      (fn (query answer) (cwp/names? answer)))
    (fn (session work input) slots)))
```

Randall’s calendar accepts a meeting and confirms the same details.
The runtime records that confirmation as the booking result.

```rbel code=graph-walkthrough-booking-calendar
(set graph-walkthrough/booking-calendar
  (graph-walkthrough/calendar 'randall-calendar 'booking-app 'book--meeting
    (graph-walkthrough/contract 'book graph-walkthrough/meeting? (fn (meeting answer) (= meeting answer)))
    (fn (session work meeting) meeting)))
```

## Build the graph

A **pack** brings the coworkers together. For this week we supply Dan’s
and Alice’s openings and store Randall’s message where he and Chief can
read it. We also include a helper to see what happens when someone else
tries to book with Chief’s permission.

```rbel code=graph-walkthrough-pack
(set graph-walkthrough/pack
  (cwp/define--pack
    (record/create
      'ref 'office
      'parameters nil
      'resources '((message ((readers (randall chief))
                             (data ((author randall)
                                    (text "Book 30 minutes with Dan and Alice next week."))))))
      'capabilities '(read-resource schedule availability book execute--invocation complete--invocation)
      'coworkers
        (list graph-walkthrough/randall graph-walkthrough/assistant
              (graph-walkthrough/free 'dan 'dan-app '(monday-9 tuesday-10))
              (graph-walkthrough/free 'alice 'alice-app '(tuesday-10 friday-3))
              graph-walkthrough/booking-calendar
              (cwp/define--coworker
                (record/create
                  'ref 'helper
                  'integrations '((helper-repl rbel-session session))
                  'default_integration 'helper-repl))))))
```

### Who has permission?

Randall owns the graph. A **grant** gives a specific coworker permission
to exercise a capability. Randall can ask Chief to schedule a meeting
under `ask`. Chief already holds `check` for availability and `reserve`
for booking. Each calendar has permission to receive and complete its
own work.

```rbel code=graph-walkthrough-graph
(set graph-walkthrough/setup
  '((ref week) (runtime_ref local) (owner_ref randall) (parameters nil)
      (grants ((ask randall (schedule read-resource)) (inspect helper (read-resource))
               (respond chief (execute--invocation complete--invocation read-resource))
               (check chief (availability)) (reserve chief (book))
               (dan-run dan (execute--invocation complete--invocation))
               (alice-run alice (execute--invocation complete--invocation))
               (calendar-run randall-calendar (execute--invocation complete--invocation))))
      (execution_grants (((dan dan-app) (dan-run)) ((alice alice-app) (alice-run))
                         ((randall-calendar booking-app) (calendar-run))))))

(set graph-walkthrough/graph
  (cwr/create--graph graph-walkthrough/pack graph-walkthrough/setup
    (list '(rbel-session session nil)
          (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))))
```

The runtime opens a **session** for Randall through `randall-repl` and
another for Chief through `chief-repl`. Each session identifies the
coworker making a request. We’ll use
`graph-walkthrough/inspect` to read records as Chief and `graph-walkthrough/review` to read
them as Randall. That lets us compare what each can see afterward.

```rbel code=graph-walkthrough-sessions
(def graph-walkthrough/open (actor route) (cwr/open--session 'local graph-walkthrough/graph actor route))
(set graph-walkthrough/owner (graph-walkthrough/open 'randall 'randall-repl))
(set graph-walkthrough/session (graph-walkthrough/open 'chief 'chief-repl))
(def graph-walkthrough/read (session ref grants)
  (record/get (cwr/read--resource session ref 'latest grants) 'data))
(def graph-walkthrough/inspect (ref) (graph-walkthrough/read graph-walkthrough/session ref '(respond)))
(def graph-walkthrough/review (ref) (graph-walkthrough/read graph-walkthrough/owner ref '(ask)))
```

## Randall asks Chief to schedule the meeting

The graph now has everything Chief needs to start work. Our first
check follows Randall’s message from his session to Chief’s.

Each check calls `graph-walkthrough/expect` with a name, an actual result, and an
expected result. A match returns the check’s name. A mismatch stops
the run and reports the name and the unexpected value.

```rbel code=graph-walkthrough-expect
(def graph-walkthrough/expect (name actual expected)
  (if (= actual expected) name (err (list name actual))))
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
(def graph-walkthrough/message-ref (invocation)
  (pipe invocation
    (record/get 'input)
    (record/get 'source_message_ref)))

(set graph-walkthrough/input
  (record/create 'source_message_ref (cwr/get--graph-resource-ref graph-walkthrough/graph 'message)))
(set graph-walkthrough/work
  (cwr/request--invocation graph-walkthrough/owner 'chief 'schedule--meeting
    (record/create 'request_id "sync" 'input graph-walkthrough/input) '(ask)))

(graph-walkthrough/expect 'graph-walkthrough-receive
  (pipe (cwr/receive--invocation graph-walkthrough/session graph-walkthrough/work '(respond))
    (graph-walkthrough/message-ref)
    (graph-walkthrough/inspect)
    (record/get 'text))
  '"Book 30 minutes with Dan and Alice next week.")
```

## Find a time Dan and Alice share

Chief links each calendar request to Randall’s invocation. That link
tells us which job the request belongs to. Each calendar still needs
its own permission to receive the work and return an answer.

```rbel code=graph-walkthrough-children
(def graph-walkthrough/request (target action key input grants)
  (cwr/request--invocation graph-walkthrough/session target action
    (record/create 'request_id key 'input input
                   'parent_invocation_ref graph-walkthrough/work) grants))

(def graph-walkthrough/run (work actor route grant)
  (let outcome (cwr/run--invocation (graph-walkthrough/open actor route) work (list grant))
    (record/get (graph-walkthrough/inspect outcome) 'result)))
```

Randall asked for half an hour next week. Chief sends that query to
both calendars with the `check` grant.

```rbel code=graph-walkthrough-availability
(set graph-walkthrough/query (record/create 'minutes 30 'week 'next))
(set graph-walkthrough/dan
  (graph-walkthrough/request 'dan 'check--availability "dan" graph-walkthrough/query '(check)))
(set graph-walkthrough/alice
  (graph-walkthrough/request 'alice 'check--availability "alice" graph-walkthrough/query '(check)))
```

Each calendar returns its openings. `common` keeps the times that appear
in both replies. Dan and Alice share just one opening, Tuesday at 10.

```rbel code=graph-walkthrough-replies
(set graph-walkthrough/dan-free
  (graph-walkthrough/run graph-walkthrough/dan 'dan 'dan-app 'dan-run))
(set graph-walkthrough/alice-free
  (graph-walkthrough/run graph-walkthrough/alice 'alice 'alice-app 'alice-run))
(set graph-walkthrough/common
  (common graph-walkthrough/dan-free graph-walkthrough/alice-free))

(graph-walkthrough/expect 'graph-walkthrough-overlap
  graph-walkthrough/common
  '(tuesday-10))
```

## Book the meeting

The query already specifies the duration and week. Chief adds the
shared opening and the two guests. `record/with` returns a new meeting
record and leaves the query unchanged.

```rbel code=graph-walkthrough-choice
(set graph-walkthrough/choice
  (record/with graph-walkthrough/query
    'start (first graph-walkthrough/common)
    'guests '(dan alice)))
```

Chief presents `reserve` to book the meeting on Randall’s calendar.
The booking record links back to Randall’s request. It identifies Chief
as the caller and records the grant Chief presented.

```rbel code=graph-walkthrough-book
(graph-walkthrough/expect 'graph-walkthrough-book
  (do (set graph-walkthrough/booking (graph-walkthrough/request 'randall-calendar 'book--meeting "book" graph-walkthrough/choice '(reserve)))
      (set graph-walkthrough/booked (graph-walkthrough/run graph-walkthrough/booking 'randall-calendar 'booking-app 'calendar-run))
      (let record (graph-walkthrough/inspect graph-walkthrough/booking)
        (list (= graph-walkthrough/work (record/get record 'parent_invocation_ref))
              (record/get record 'caller_ref) (record/get record 'requested_grant_refs)
              (record/get graph-walkthrough/booked 'start))))
  '(t chief (reserve) tuesday-10))
```

Chief returns the confirmed meeting to Randall. That completes the
original scheduling request.

```rbel code=graph-walkthrough-complete
(graph-walkthrough/expect 'graph-walkthrough-complete
  (record/get (cwr/submit--result graph-walkthrough/session graph-walkthrough/work
               (record/create 'submission_id "booked" 'result graph-walkthrough/booked) '(respond)) 'complete)
  't)
```

## What can Randall verify?

Randall can read his message and the confirmation for Tuesday at 10.
The grant he sees on his request is `ask`. It explains why he could
ask Chief to schedule the meeting. To see `reserve`, he’d need to
read Chief’s separate request to the calendar.

```rbel code=graph-walkthrough-review
(graph-walkthrough/expect 'graph-walkthrough-review
  (let record (graph-walkthrough/review graph-walkthrough/work)
    (list (pipe record
            (graph-walkthrough/message-ref)
            (graph-walkthrough/review)
            (record/get 'author))
          (record/get record 'requested_grant_refs)
          (pipe record
            (record/get 'final_outcome_ref)
            (graph-walkthrough/review)
            (record/get 'result))))
  '(randall (ask) ((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))))
```

Even with the exact references, Randall can’t read either availability
exchange or the successful booking exchange. Chief can read all three.
The access check compares the runtime’s checkpoint before and after
those reads to confirm that reviewing the work leaves the graph unchanged.

```rbel code=graph-walkthrough-access
(graph-walkthrough/expect 'graph-walkthrough-access
  (let before (first (cwr/get--graph-state graph-walkthrough/graph))
    (and (all (fn (work)
                (let record (graph-walkthrough/inspect work)
                  (let reply (record/get record 'final_outcome_ref)
                    (and (= graph-walkthrough/work (record/get record 'parent_invocation_ref))
                         (graph-walkthrough/inspect reply)
                         (no (safe (list (graph-walkthrough/review work))))
                         (no (safe (list (graph-walkthrough/review reply))))))))
              (list graph-walkthrough/dan graph-walkthrough/alice graph-walkthrough/booking))
         (= before (first (cwr/get--graph-state graph-walkthrough/graph)))))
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
(graph-walkthrough/expect 'graph-walkthrough-denial
  (let graph-walkthrough/denied
       (cwr/request--invocation graph-walkthrough/session 'randall-calendar 'book--meeting
         (record/create 'request_id "check-only" 'input graph-walkthrough/choice) '(check))
      (list (record/get (graph-walkthrough/inspect graph-walkthrough/denied) 'executor_ref)
            (record/get (graph-walkthrough/inspect (cwr/await--outcome graph-walkthrough/session graph-walkthrough/denied)) 'result)))
  '(nil ((reason permission-denied))))
```

### The helper presents Chief’s booking grant

The helper knows the meeting details and the name of the right grant.
The runtime checks the helper’s session and denies the request. Giving
the helper booking authority would require a grant of its own. This
runtime can’t issue one while the job is underway.

```rbel code=graph-walkthrough-helper
(graph-walkthrough/expect 'graph-walkthrough-helper
  (let helper (graph-walkthrough/open 'helper 'helper-repl)
    (let work (cwr/request--invocation helper 'randall-calendar 'book--meeting
                 (record/create 'request_id "helper" 'input graph-walkthrough/choice) '(reserve))
      (record/get (graph-walkthrough/read helper (cwr/await--outcome helper work) '(inspect)) 'result)))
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
