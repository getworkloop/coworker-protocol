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
(load "scheduler.rbel.md")

(def confirm--meeting (randall-session chief-session parent result)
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

Try Chief’s grant as Scheduler, change the meeting, and try to issue
another grant. Then make the authorized call twice with the same request
ID. A retry returns the original result. A new request cannot spend
the grant again. Randall can inspect who issued the grant, which
authority allowed it and which booking used it.

```rbel code=limits
(def attempt (session task meeting grant key)
  (scenarios/office/book--meeting session task meeting (list grant) key))

(scenarios/office/check--result 'grant-covers-only-one-exact-booking
  (let (randall-session chief-session parent meeting) (scenarios/office/start--scheduling-request t)
    (withs (scheduler-session (scenarios/office/open--scheduler-session chief-session)
            task (scenarios/office/assign--scheduler-task chief-session parent 'arrange--booking meeting)
            grant (cwr/issue--grant chief-session 'share task)
            onward (safe (cwr/issue--grant scheduler-session grant task))
            work (cwr/receive--invocation scheduler-session task '(assist))
            borrowed (attempt scheduler-session task meeting 'reserve "borrowed")
            changed (attempt scheduler-session task (record/with meeting 'minutes 60) grant "longer")
            guests (attempt scheduler-session task (record/with meeting 'guests '(dan)) grant "guests")
            friday (attempt scheduler-session task (record/with meeting 'start 'friday-3) grant "friday")
            booking (attempt scheduler-session task meeting grant "first")
            too-late (safe (cwr/revoke--grant randall-session grant))
            retry (attempt scheduler-session task meeting grant "first")
            reissued (cwr/issue--grant chief-session 'share task)
            again (attempt scheduler-session task meeting reissued "second")
            audit (cwr/read--resource randall-session grant))
      (list onward (record/get borrowed 'status_code) (record/get changed 'status_code)
            (record/get guests 'status_code) (record/get friday 'status_code) (= grant reissued)
            (record/get booking 'status_code) too-late (= booking retry) (record/get again 'status_code)
            (record/get audit 'issuer) (record/get audit 'recipient) (record/get audit 'authority_ref)
            (= task (record/get audit 'task_ref))
            (= (record/get booking 'invocation_ref) (record/get audit 'used_by)))))
  '(nil 403 403 403 403 t 200 nil t 403 chief scheduler share t t))
```

[Try the same choice in chat](chief-chat.rbel.md).

What if Alice takes another meeting before Scheduler books?
[Change the calendars or withdraw permission](changes.rbel.md).
