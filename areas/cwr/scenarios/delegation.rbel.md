# Who books the meeting?

Randall asks Chief for 30 minutes with Dan and Alice next week.
Scheduler can find a time. Can Scheduler also book it?

Run this chapter from the repository root. All calendars are simulated.
You can run the checks without a model account or a network connection.

```sh
./coworkers/bin/rbel areas/cwr/scenarios/delegation.rbel.md
```

## Give Scheduler the search

In each run, [Scheduler](scheduler.rbel.md) checks both calendars with
its own `lookup` grant. Only Tuesday at 10 works for both guests. We
start a fresh graph each time so the first booking cannot affect the next.

```rbel code=delegation-office
(load "scheduler.rbel.md")

(def-local start--request (delegate)
  (withs (graph (cwr/create--graph office/team (office/configure--team delegate)
                 (list '(rbel-session session nil)
                       (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
          owner (cwr/open--session 'local graph 'randall 'randall-repl)
          chief (cwr/open--session 'local graph 'chief 'chief-repl)
          input (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message))
          parent (cwr/request--invocation owner 'chief 'schedule--meeting
                   (record/create 'request_id "sync" 'input input) '(ask))
          work (cwr/receive--invocation chief parent '(respond))
          slots (office/find--time chief parent))
    (office/check--result 'shared-time slots '(tuesday-10))
    (list owner chief parent (record/with office/query 'start (first slots) 'guests '(dan alice)))))

(def-local confirm--meeting (owner chief parent result)
  (let receipt (cwr/submit--result chief parent
                 (record/create 'submission_id "confirmation" 'result result) '(respond))
    (record/get (office/read--resource owner (record/get receipt 'outcome_ref) '(ask)) 'result)))
```

## “Book it.”

Chief can use `reserve` directly. This graph gives Chief no authority
to issue a grant to Scheduler.

```rbel code=direct-booking
(office/check--result 'chief-books
  (let (owner chief parent meeting) (start--request nil)
    (let outcome (office/book--meeting chief parent meeting '(reserve) "direct")
      (confirm--meeting owner chief parent (record/get outcome 'result))))
  office/meeting)
```

## “Have Scheduler book it.”

First, try the same permissions. Chief can still ask Scheduler to take
the job. CWR refuses to issue a grant. Chief leaves the booking undone.

```rbel code=missing-authority
(office/check--result 'chief-cannot-issue
  (let (owner chief parent meeting) (start--request nil)
    (office/delegate--booking chief parent meeting))
  '((reason delegation-denied)))
```

Now give Chief the `share` delegation authority. Scheduler receives one
grant for this meeting and uses it on Randall’s calendar. Randall reads
the same confirmation as before.

```rbel code=delegated-booking
(office/check--result 'scheduler-books
  (let (owner chief parent meeting) (start--request t)
    (confirm--meeting owner chief parent (office/delegate--booking chief parent meeting)))
  office/meeting)
```

## Test the limits

Try Chief’s grant as Scheduler, change the meeting, and try to issue
another grant. Then make the authorized call twice with the same request
ID. A retry returns the original result. A new request cannot spend
the grant again. Randall can inspect who issued the grant, which
authority allowed it and which booking used it.

```rbel code=limits
(def-local attempt (session task meeting grant key)
  (office/book--meeting session task meeting (list grant) key))

(office/check--result 'one-meeting-only
  (let (owner chief parent meeting) (start--request t)
    (withs (scheduler (office/open--scheduler chief)
            task (office/request--task chief parent 'arrange--booking meeting)
            grant (cwr/issue--grant chief 'share task)
            onward (safe (cwr/issue--grant scheduler grant task))
            work (cwr/receive--invocation scheduler task '(assist))
            borrowed (attempt scheduler task meeting 'reserve "borrowed")
            changed (attempt scheduler task (record/with meeting 'minutes 60) grant "longer")
            guests (attempt scheduler task (record/with meeting 'guests '(dan)) grant "guests")
            booking (attempt scheduler task meeting grant "first")
            retry (attempt scheduler task meeting grant "first")
            reissued (cwr/issue--grant chief 'share task)
            again (attempt scheduler task meeting reissued "second")
            audit (office/read--resource owner grant '(ask)))
      (list onward (record/get borrowed 'status_code) (record/get changed 'status_code)
            (record/get guests 'status_code) (= grant reissued)
            (record/get booking 'status_code) (= booking retry) (record/get again 'status_code)
            (record/get audit 'issuer) (record/get audit 'recipient) (record/get audit 'authority_ref)
            (= task (record/get audit 'task_ref))
            (= (record/get booking 'invocation_ref) (record/get audit 'used_by)))))
  '(nil 403 403 403 t 200 t 403 chief scheduler share t t))
```

[Try the same choice in chat](chief-chat.rbel.md).
