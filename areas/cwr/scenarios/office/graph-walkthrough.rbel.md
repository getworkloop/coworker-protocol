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
the calendars locally. [Run the example](#run-the-example) to follow the
checks.

The [Coworker Runtime](../../runtime.rbel.md) keeps track of requests.
Its software adapter runs the functions that answer for the calendars.

RBel uses Lisp’s convention for function calls. The opening parenthesis
comes before the function name, so `load("file")` becomes `(load "file")`.
The first call loads the runtime and the second loads the adapter.

```rbel code=graph-walkthrough-setup
(namespace scenarios)
(load "../../runtime.rbel.md")
(load "../../adapters/software.rbel.md")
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
(set office/chief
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
(export office/chief)
```

### The calendars

Each calendar offers one action. A software integration connects
that action to the function that performs it.

```rbel code=graph-walkthrough-calendars
(def define--calendar (calendar-ref integration action contract handler)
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
(def define--availability-calendar (calendar-ref integration slots)
  (define--calendar calendar-ref integration 'check--availability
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
(set adapters
  (list '(rbel-session session nil)
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))

(set graph
  (cwr/create--graph scenarios/office/pack 'randall scenarios/office/setup adapters))

(set second-office
  (cwr/create--graph scenarios/office/pack 'randall
    (record/with scenarios/office/setup 'ref 'second-week) adapters))
```

The runtime opens a **session** for Randall through `randall-repl` and
another for Chief through `chief-repl`. Each session identifies the
coworker making a request. The graph supplies the runtime. Each
coworker’s default integration is used unless we name another one.
The session tells CWR whose grants and resource access to check.

```rbel code=graph-walkthrough-sessions
(set randall-session (cwr/open--session graph 'randall))
(set chief-session (cwr/open--session graph 'chief))
```

## Randall asks Chief to schedule the meeting

The graph now has everything Chief needs to start work. Our first
check follows Randall’s message from his session to Chief’s.

Each check calls `scenarios/office/check--result` with a name, an actual result, and an
expected result. A match returns the check’s name. A mismatch stops
the run and reports the name and the unexpected value.

```rbel code=graph-walkthrough-expect
(def office/check--result (name actual expected)
  (if (= actual expected) name (err (list name actual))))
(export office/check--result)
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

```rbel code=chief-reads-randalls-request
(def get--source-message-ref (invocation)
  (pipe invocation
    (record/get 'input)
    (record/get 'source_message_ref)))

(set input
  (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message)))
(set scheduling-request
  (cwr/request--invocation randall-session 'chief 'schedule--meeting
    (record/create 'request_id "sync" 'input input) '(ask)))

(scenarios/office/check--result 'chief-reads-randalls-request
  (let invocation (cwr/receive--invocation chief-session scheduling-request '(respond))
    (record/get (cwr/read--resource chief-session (get--source-message-ref invocation)) 'text))
  '"Book 30 minutes with Dan and Alice next week.")
```

## Find a time Dan and Alice share

Chief links each calendar request to Randall’s invocation. That link
tells us which job the request belongs to. Each calendar still needs
its own permission to receive the work and return an answer.

```rbel code=graph-walkthrough-children
(def request--action (target action request-id input grants)
  (cwr/request--invocation chief-session target action
    (record/create 'request_id request-id 'input input
                   'parent_invocation_ref scheduling-request) grants))

(def run--action (work calendar grant)
  (let outcome (cwr/run--invocation (cwr/open--session graph calendar) work (list grant))
    (record/get (cwr/read--resource chief-session outcome) 'result)))
```

Randall asked for half an hour next week. Chief sends that query to
both calendars with the `check` grant.

```rbel code=graph-walkthrough-availability
(set office/availability-query (record/create 'minutes 30 'week 'next))
(export office/availability-query)
(set dan-request
  (request--action 'dan 'check--availability "dan" scenarios/office/availability-query '(check)))
(set alice-request
  (request--action 'alice 'check--availability "alice" scenarios/office/availability-query '(check)))
```

Each calendar returns its openings. `common` keeps the times that appear
in both replies. Dan and Alice share just one opening, Tuesday at 10.

```rbel code=graph-walkthrough-replies
(set dans-openings
  (run--action dan-request 'dan 'dan-run))
(set alices-openings
  (run--action alice-request 'alice 'alice-run))
(set shared-openings
  (common dans-openings alices-openings))

(scenarios/office/check--result 'chief-finds-a-shared-opening
  shared-openings
  '(tuesday-10))
```

## Book the meeting

The query already specifies the duration and week. Chief adds the
shared opening and the two guests. `record/with` returns a new meeting
record and leaves the query unchanged.

```rbel code=graph-walkthrough-choice
(set meeting
  (record/with scenarios/office/availability-query
    'start (first shared-openings)
    'guests '(dan alice)))
```

Chief presents `reserve` to book the meeting on Randall’s calendar.
The booking record links back to Randall’s request. It identifies Chief
as the caller and records the grant Chief presented.

```rbel code=chief-books-the-meeting
(set booking-request
  (request--action 'randall-calendar 'book--meeting "book" meeting '(reserve)))
(set confirmation
  (run--action booking-request 'randall-calendar 'calendar-run))
(scenarios/office/check--result 'chief-books-the-meeting
  (let record (cwr/read--resource chief-session booking-request)
    (list (= scheduling-request (record/get record 'parent_invocation_ref))
          (record/get record 'caller_ref)
          (record/get record 'requested_grant_refs)
          (record/get confirmation 'start)))
  '(t chief (reserve) tuesday-10))
```

Chief returns the confirmed meeting to Randall. That completes the
original scheduling request.

```rbel code=chief-confirms-the-booking
(scenarios/office/check--result 'chief-confirms-the-booking
  (record/get (cwr/submit--result chief-session scheduling-request
               (record/create 'submission_id "booked" 'result confirmation) '(respond)) 'complete)
  't)
```

## What can Randall verify?

Randall can read his message and the confirmation for Tuesday at 10.
The grant he sees on his request is `ask`. It explains why he could
ask Chief to schedule the meeting. To see `reserve`, he’d need to
read Chief’s separate request to the calendar.

```rbel code=randall-reviews-the-booking
(scenarios/office/check--result 'randall-reviews-the-booking
  (let record (cwr/read--resource randall-session scheduling-request)
    (with (message (cwr/read--resource randall-session (get--source-message-ref record))
           outcome (cwr/read--resource randall-session (record/get record 'final_outcome_ref)))
      (list (record/get message 'author)
            (record/get record 'requested_grant_refs)
            (record/get outcome 'result))))
  '(randall (ask) ((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))))
```

Even with the exact references, Randall can’t read either availability
exchange or the successful booking exchange. Chief can read all three.
The access check compares the runtime’s checkpoint before and after
those reads to confirm that reviewing the work leaves the graph unchanged.

```rbel code=randall-cannot-read-private-calendar-exchanges
(scenarios/office/check--result 'randall-cannot-read-private-calendar-exchanges
  (let before (first (cwr/get--graph-state graph))
    (and (all (fn (work)
                (let record (cwr/read--resource chief-session work)
                  (let reply (record/get record 'final_outcome_ref)
                    (and (= scheduling-request (record/get record 'parent_invocation_ref))
                         (cwr/read--resource chief-session reply)
                         (no (safe (list (cwr/read--resource randall-session work))))
                         (no (safe (list (cwr/read--resource randall-session reply))))))))
              (list dan-request alice-request booking-request))
         (= before (first (cwr/get--graph-state graph)))))
  't)
```

## Did the other office book anything?

Read the second graph’s history after Chief finishes in the first.
Checkpoint zero means the second office still has only its initial data.

```rbel code=offices-keep-separate-histories
(scenarios/office/check--result 'second-office-has-no-bookings
  (list (< 0 (first (cwr/get--graph-state graph)))
        (first (cwr/get--graph-state second-office)))
  '(t 0))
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

```rbel code=availability-grant-cannot-book
(scenarios/office/check--result 'availability-grant-cannot-book
  (let denied
       (cwr/request--invocation chief-session 'randall-calendar 'book--meeting
         (record/create 'request_id "check-only" 'input meeting) '(check))
      (list (record/get (cwr/read--resource chief-session denied) 'executor_ref)
            (record/get (cwr/read--resource chief-session (cwr/await--outcome chief-session denied)) 'result)))
  '(nil ((reason permission-denied))))
```

### The helper presents Chief’s booking grant

The helper knows the meeting details and the name of the right grant.
The runtime checks the helper’s session and denies the request. Giving
the helper booking authority would require a grant of its own. This graph gives
Chief no delegation authority. [Who books the meeting?](delegation.rbel.md)
shows how Chief can issue a limited grant when authorized.

```rbel code=helper-cannot-borrow-chiefs-grant
(scenarios/office/check--result 'helper-cannot-borrow-chiefs-grant
  (let helper-session (cwr/open--session graph 'helper)
    (let work (cwr/request--invocation helper-session 'randall-calendar 'book--meeting
                 (record/create 'request_id "helper" 'input meeting) '(reserve))
      (record/get (cwr/read--resource helper-session (cwr/await--outcome helper-session work)) 'result)))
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
[development shell](../../../../README.md).

```sh
./coworkers/bin/rbel areas/cwr/scenarios/office/graph-walkthrough.rbel.md
```

The two `load` calls each print `nil`. A successful run then prints the
names of all nine checks, from `chief-reads-randalls-request` to `helper-cannot-borrow-chiefs-grant`.

[Let Codex play Chief](chief.rbel.md) to see how a model chooses which
calendar to ask first and which opening to book.

```rbel code=dotted-template
(scenarios/office/check--result 'preserve-dotted-data
  (cwr/expand--template '((data (lit . x))) nil nil) '((data (lit . x))))
```
