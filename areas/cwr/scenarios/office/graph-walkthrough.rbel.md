# Anatomy of a coworker graph

Load [the office pack](pack.rbel.md) and create two independent graphs.
Randall asks Chief to book 30 minutes next week with Dan and Alice.
Only Tuesday at 10 works for both.

```rbel code=instantiate-office
(require "pack.rbel.md")
(set adapters scenarios/office/adapters)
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

Randall uses his `ask` grant to request `schedule--meeting`. The runtime
records this particular request as an **invocation**. Chief receives
it and follows the reference back to Randall’s original words.

Both coworkers can find the message reference in the invocation’s
`input` field. Chief uses it to read the request now. Randall will
use it later to review the work.

`pipeline` passes each result to the next call as its first argument.
Starting with the invocation, the first `record/get` reads the input.
The second reads the message reference from that input.

```rbel code=chief-reads-randalls-request
(define-function get--source-message-ref (invocation)
  (pipeline invocation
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
(define-function request--action (target action request-id input grants)
  (cwr/request--invocation chief-session target action
    (record/create 'request_id request-id 'input input
                   'parent_invocation_ref scheduling-request) grants))

(define-function run--action (work calendar grant)
  (let outcome (cwr/run--invocation (cwr/open--session graph calendar) work (list grant))
    (record/get (cwr/read--resource chief-session outcome) 'result)))
```

Randall asked for half an hour next week. Chief sends that query to
both calendars with the `check` grant.

```rbel code=graph-walkthrough-availability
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
  (bel/common dans-openings alices-openings))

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
    (bel/with (message (cwr/read--resource randall-session (get--source-message-ref record))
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
    (and (all? (list dan-request alice-request booking-request)
               (function (work)
                 (let record (cwr/read--resource chief-session work)
                   (let reply (record/get record 'final_outcome_ref)
                     (and (= scheduling-request (record/get record 'parent_invocation_ref))
                          (cwr/read--resource chief-session reply)
                          (not (safe (list (cwr/read--resource randall-session work))))
                          (not (safe (list (cwr/read--resource randall-session reply)))))))))
         (= before (first (cwr/get--graph-state graph)))))
  't)
```

## How did Chief do?

Randall uses an executable rubric to grade the recorded result.
A perfect match gets +3. A different booking would need correction.
The grade records which version of the rubric made that judgment.

```rbel code=grade-the-booking
(set receipt-ref (record/get (cwr/read--resource randall-session scheduling-request) 'final_outcome_ref))
(define-function grade--booking (receipt)
  (if (= (record/get receipt 'result) meeting) +3 -2))
(set assessment
  (cwr/grade--resource randall-session receipt-ref
    (grade--booking (cwr/read--resource randall-session receipt-ref)) nil 'exact-meeting-v1))
(scenarios/office/check--result 'chief-sees-randalls-grade
  (record/get (cwr/read--resource chief-session assessment) 'score) 3)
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

A successful run prints the names of all ten checks, from `chief-reads-randalls-request` to `helper-cannot-borrow-chiefs-grant`.

[Let Codex play Chief](chief.rbel.md) to see how a model chooses which
calendar to ask first and which opening to book.

```rbel code=dotted-template
(scenarios/office/check--result 'preserve-dotted-data
  (cwr/expand--template '((data (lit . x))) nil nil) '((data (lit . x))))
```
