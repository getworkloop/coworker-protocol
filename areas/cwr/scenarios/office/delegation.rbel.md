# Who books the meeting?

Randall asks Chief for 30 minutes with Dan and Alice next week.
Scheduler can find a time. Can Scheduler also book it?

Run this chapter from the repository root. All calendars are simulated.
You can run the checks without a model account or a network connection.

```sh
./coworkers/bin/rbel areas/cwr/scenarios/office/delegation.rbel.md
```

## Give Scheduler the search

In each run, [Scheduler](scheduler.rbel.md) checks both calendars with
its own `lookup` grant. Only Tuesday at 10 works for both guests. We
start a fresh graph each time so the first booking cannot affect the next.

```rbel code=delegation-office
(require "scheduler.rbel.md")

(define-function confirm--meeting (randall-session chief-session parent result)
  (let receipt (cwr/submit--result chief-session parent
                 (record/create 'submission_id "confirmation" 'result result) '(respond))
    (record/get (cwr/read--resource randall-session (record/get receipt 'outcome_ref)) 'result)))
```

## “Book it.”

Chief can use `reserve` directly. This graph gives Chief no authority
to issue a grant to Scheduler.

```rbel code=direct-booking
(scenarios/office/check--result 'chief-books-directly
  (let (randall-session chief-session parent meeting) (scenarios/office/start--scheduling-request nil)
    (let outcome (scenarios/office/book--meeting chief-session parent meeting '(reserve) "direct")
      (confirm--meeting randall-session chief-session parent (record/get outcome 'result))))
  scenarios/office/tuesday-meeting)
```

## “Have Scheduler book it.”

First, try the same permissions. Chief can still ask Scheduler to take
the job. CWR refuses to issue a grant. Chief leaves the booking undone.

```rbel code=missing-authority
(scenarios/office/check--result 'chief-cannot-issue-without-authority
  (let (randall-session chief-session parent meeting) (scenarios/office/start--scheduling-request nil)
    (scenarios/office/delegate--booking chief-session parent meeting))
  '((reason delegation-denied)))
```

Now give Chief the `share` delegation authority. Scheduler receives one
grant for this meeting and uses it on Randall’s calendar. Randall reads
the same confirmation as before.

```rbel code=delegated-booking
(scenarios/office/check--result 'scheduler-books-the-approved-meeting
  (let (randall-session chief-session parent meeting) (scenarios/office/start--scheduling-request t)
    (confirm--meeting randall-session chief-session parent (scenarios/office/delegate--booking chief-session parent meeting)))
  scenarios/office/tuesday-meeting)
```

## Test the limits

For [#276](https://github.com/getworkloop/coworker-protocol/issues/276),
Scheduler needs to distinguish a changed meeting from a spent or
[revoked grant](changes.rbel.md). The application decides how to recover.

Try Friday instead of Tuesday. Scheduler sees that `start` changed. The
calendar sees only the denial. The grant still covers Tuesday. Book it,
then retry with the same request ID to recover the original result.

With a fresh request ID, Scheduler gets `grant-already-used`. The refusal
contains no link to the original request. Scheduler can read `used_by` on
the grant to find that request and check its outcome.

```rbel code=limits
(define-function attempt (session task meeting grant key)
  (scenarios/office/book--meeting session task meeting (list grant) key))

(define-function refusal (outcome)
  (list (record/get outcome 'status_code) (record/get outcome 'result)))

(scenarios/office/check--result 'grant-covers-only-one-exact-booking
  (let (randall-session chief-session parent meeting) (scenarios/office/start--scheduling-request t)
    (with (scheduler-session (scenarios/office/open--scheduler-session chief-session)
            task (scenarios/office/assign--scheduler-task chief-session parent 'arrange--booking meeting)
            grant (cwr/issue--grant chief-session 'share task)
            onward (safe (cwr/issue--grant scheduler-session grant task))
            work (cwr/receive--invocation scheduler-session task '(assist))
            wrong-caller (attempt chief-session parent meeting grant "wrong-caller")
            borrowed (attempt scheduler-session task meeting 'reserve "borrowed")
            changed (attempt scheduler-session task (record/with meeting 'minutes 60) grant "longer")
            guests (attempt scheduler-session task (record/with meeting 'guests '(dan)) grant "guests")
            friday (attempt scheduler-session task (record/with meeting 'start 'friday-3) grant "friday")
            both (attempt scheduler-session task
                   (record/with meeting 'start 'friday-3 'guests '(dan)) grant "both")
            unused (not (record/get (cwr/read--resource scheduler-session grant) 'used_by))
            graph (second (cwr/resolve--session scheduler-session))
            outcome-ref (cwr/await--outcome scheduler-session (record/get friday 'invocation_ref))
            calendar-view (cwr/read--record graph 'randall-calendar outcome-ref
                            (first (cwr/get--graph-state graph)))
            booking (attempt scheduler-session task meeting grant "first")
            too-late (safe (cwr/revoke--grant randall-session grant))
            retry (attempt scheduler-session task meeting grant "first")
            reissued (cwr/issue--grant chief-session 'share task)
            again (attempt scheduler-session task meeting reissued "second")
            audit (cwr/read--resource randall-session grant))
      (list onward (refusal wrong-caller) (refusal borrowed)
            (refusal changed) (refusal guests) (refusal friday)
            (refusal both) unused (refusal (third (rest calendar-view)))
            (= grant reissued) (record/get booking 'status_code) too-late (= booking retry)
            (refusal again)
            (record/get audit 'issuer) (record/get audit 'recipient) (record/get audit 'authority_ref)
            (= task (record/get audit 'task_ref))
            (= (record/get booking 'invocation_ref) (record/get audit 'used_by)))))
  '(nil (403 ((reason permission-denied))) (403 ((reason permission-denied)))
    (403 ((reason permission-denied) (explanation ((reason input-mismatch) (fields (minutes))))))
    (403 ((reason permission-denied) (explanation ((reason input-mismatch) (fields (guests))))))
    (403 ((reason permission-denied) (explanation ((reason input-mismatch) (fields (start))))))
    (403 ((reason permission-denied) (explanation ((reason input-mismatch) (fields (start guests))))))
    t (403 ((reason permission-denied)))
    t 200 nil t
    (403 ((reason permission-denied) (explanation ((reason grant-already-used)))))
    chief scheduler share t t))
```

[Try the same choice in chat](chief-chat.rbel.md).

What if Alice takes another meeting before Scheduler books?
[Change the calendars or withdraw permission](changes.rbel.md).
