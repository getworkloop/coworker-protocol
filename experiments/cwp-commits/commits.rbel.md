# Local drafts and mainline acceptance

Ada previews two edits while Bob changes a private record. Can both edits
still publish? This CWP experiment gives current access and dependencies
priority over a successful preview. Run it from the repository root in
the development shell.

```sh
coworkers/bin/rbel experiments/cwp-commits/commits.rbel.md
```

## Preview an edit

A snapshot holds the tip, one current row per entity, accepted commits
and pending notifications. Each row lists a key, readers and value.
The host keeps snapshots and retry results private. Ada sees only rows she can read.

```rbel code
(namespace experiment/commits)
(define-function fourth (xs) (third (rest xs)))
(define-function mutation (entry) (fourth (rest entry)))
(require "~@/areas/cwp/grants.rbel.md")
(set rules '(("allow" ada board edit--card)))
(set base '(B ((secret (bob) private) (card7 (ada bob) empty)) nil nil))
(define-function view (rows actor)
  (filter rows (function ((key readers value)) (contains? readers actor))))
(define-function apply-row (rows change)
  (prepend (filter rows (function (row) (not (= (first row) (first change)))))
           change))
```

The request carries its ID, actor, action, card ref, expected value and
replacement. The same function checks the local preview and publication.

```rbel code
(define-function plan (rows grants request)
  (let (id actor action key expected replacement) request
    (let row (get key (view rows actor))
      (if (not (and row (= action 'edit--card)
                    (cwp/grants/permits? grants actor '(board) action)))
          'denied
          (if (= expected (third row))
              (list key (second row) replacement)
              'conflict)))))
```

A commit records its ref, parent, superseded ref, request and mutation.
Ada previews E on B. F needs the draft that E creates.

```rbel code
(set local (view (second base) 'ada))
(set create '(r1 ada edit--card card7 empty draft))
(set finish '(r2 ada edit--card card7 draft ready))
(set E (list 'E (first base) nil create (plan local rules create)))
(set overlay (apply-row local (mutation E)))
(set F (list 'F 'E nil finish (plan overlay rules finish)))
(unless (and (= local '((card7 (ada bob) empty)))
             (= 'conflict (plan local rules finish))
             (= '(card7 (ada bob) ready) (mutation F))
             (= 'empty (third (get 'card7 (second base))))
             (not (fourth base)))
  (error 'preview))
```

## Replay on mainline

The host assigns fresh refs and runs the request again with current grants.
Only an accepted change queues a notification. No sender runs here.

```rbel code
(define-function replay ((tip rows history pending) grants old request fresh)
  (let change (plan rows grants request)
    (if (contains? '(denied conflict) change) change
        (list fresh (apply-row rows change)
              (prepend history (list fresh tip old request change))
              (prepend pending (list 'notify (first request)))))))
```

An exact retry leaves the host state unchanged. A reused ID with different
input fails. For this two-edit stack, the parent must be B or the draft
superseded by the latest accepted commit.

```rbel code
(define-function accept (state grants (old parent prior request cached) fresh)
  (with (history (third state)
         seen (filter history (function (entry)
                 (= (first request) (first (fourth entry))))))
    (if seen (if (= request (fourth (first seen))) state 'id-reuse)
        (or (= parent 'B) (and history (= parent (third (first history)))))
        (replay state grants old request fresh)
        'missing-parent)))
```

Bob changes only his private row at C. Ada’s requests keep their IDs and
card ref. E2 supersedes E and F2 supersedes F. Retry both after publication.

```rbel code
(set C '(C ((secret (bob) updated) (card7 (ada bob) empty)) nil nil))
(set one (accept C rules E 'E2))
(set two (accept one rules F 'F2))
(unless (= two
  '(F2 ((card7 (ada bob) ready) (secret (bob) updated))
       ((F2 E2 F (r2 ada edit--card card7 draft ready) (card7 (ada bob) ready))
        (E2 C E (r1 ada edit--card card7 empty draft) (card7 (ada bob) draft)))
       ((notify r2) (notify r1))))
  (error 'replay))
(unless (and (= two (accept (accept two rules E 'unused) rules F 'unused))
             (= 'id-reuse (accept two rules
                '(X B nil (r1 ada edit--card card7 ready empty) nil) 'unused)))
  (error 'retry))
```

## When publication stops

Another writer producing the same value cannot satisfy F’s dependency.
A competing change conflicts with E. Either losing read access or losing
the grant blocks the edit. Revoking the grant between edits leaves E2
published and only its notification pending.

```rbel code
(set hidden '(H ((card7 (bob) empty)) nil nil))
(unless (and (not (view (second hidden) 'ada))
             (= 'denied (accept hidden rules E 'unused)))
  (error 'lost-read-access))
(set lookalike '(D ((card7 (ada bob) draft)) nil nil))
(unless (= 'missing-parent (accept lookalike rules F 'unused))
  (error 'dependency))
(set race '(R ((card7 (ada bob) taken)) nil nil))
(unless (and (= 'conflict (accept race rules E 'unused))
             (= 'denied (accept C nil E 'unused))
             (= 'denied (accept one nil F 'unused))
             (= '((notify r1)) (fourth one)))
  (error 'admission))
(rbel/write-text "Local drafts and mainline acceptance passed" rbel/stdout)
```

## What this suggests for CWP

In [CWR](../../areas/cwr/runtime.rbel.md)
a checkpoint marks when a group of records becomes visible together.
I’d store each accepted commit, its writes and pending work at one checkpoint.
Drafts consume none. A checkpoint locates a graph state, while a commit
ref identifies a specific proposal or accepted revision.

This pure model assumes a trusted actor, one board, unique request IDs,
a known base B and sequential acceptance. C, H, D and R represent
heads with earlier history omitted. Only the immediately preceding draft
can satisfy a local dependency here. Open questions include how to prove
ancestry, detect changes that revert to the expected value, scope retry
receipts and their visibility, and atomically check the head and grants
at publication. Durable delivery and receiver deduplication remain untested.
