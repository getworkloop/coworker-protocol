# Local quorum actions on a dedicated CWR graph

One trusted setup. Each session may exercise only its own operations.
The versioned charter can remove authority within this scope.

```rbel code
(namespace review)
(require "~cwr")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(set revision "review-v1"
     policy '(office policy quorum)
     charter '(office authority quorum)
     roles '((admin bootstrap revoke) (author propose) (pat publish)
             (a approve) (b approve) (c approve) (d approve) (e approve)
             (reader) (guest))
     audience '(admin author pat a b c d e reader)
     grants (map roles (function (role)
               (list (first role) (first role) (prepend (rest role) 'read-resource)))))
(define-function fresh ()
  (let workers (map roles (function (role) (let actor (first role)
                 (cwp/define--coworker (record/create 'ref actor
                   'integrations (list (list actor 'local 'session)) 'default_integration actor)))))
    (cwr/create--graph
      (cwp/define--pack (record/create 'ref 'review 'parameters nil 'resources nil
        'capabilities '(bootstrap revoke propose approve publish read-resource)
        'coworkers workers))
      'admin (record/create 'ref 'office 'runtime_ref 'local 'parameters nil 'grants grants)
      '((local session nil)))))
(define-function rule (version minimum)
  (record/create 'version version 'minimum minimum 'scope policy
    'type 'positive-integer-v1 'evaluator 'distinct-eligible-coworkers-v1))
(define-function ref-at (kind n) (list 'office kind n))
(define-function value (rows ref)
  (let row (get ref rows)
    (if row (third (rest row)) (error 'missing-evidence))))
(define-function allowed (rights actor operation)
  (and (contains? (third (get actor (record/get rights 'grants))) operation)
       (not (contains? (record/get rights 'revoked) (list actor operation)))))
```

## Rebuild a checkpoint from its parent and one request

A proposal's opening checkpoint pins the entire edit. Later versions
track votes and closure only. Every vote cites that immutable opening.
The sole variable policy field is the minimum.

```rbel code
(define-function tally (rights votes)
  (with (counted nil used nil excluded nil)
    (each vote votes
      (let (actor at) vote
        (let reason (if (not (allowed rights actor 'approve)) 'ineligible
                         (contains? counted actor) 'duplicate)
          (if reason (bel/push (list at actor reason) excluded)
              (do (bel/push actor counted) (bel/push at used))))))
    (record/create 'counted (reverse counted) 'approvals (reverse used)
                   'excluded (reverse excluded))))
; Reconstruct the proposal from its opening request and every later
; approval invocation. Refuse a changed payload or incomplete vote index.
(define-function reviewed (rows target old)
  (with (opening (value rows (ref-at 'invocation target))
         input (record/get opening 'command)
         votes nil cursor rows)
    (unless (and (= input (list 'propose (record/get old 'version) (third input)))
                 (integer? (third input)) (> (third input) 0)
                 (not (= (third input) (record/get old 'minimum))))
      (error 'stale))
    (while (and cursor (> (second (first cursor)) target))
      (let (ref at readers data) (bel/pop cursor)
        (when (and (= ref (ref-at 'invocation at))
                   (= (record/get data 'command) (list 'approve target)))
          (let actor (record/get data 'caller)
            (unless (allowed (value cursor charter) actor 'approve)
              (error 'invalid-approval))
            (bel/push (list actor at) votes)))))
    (record/create 'revision target 'base (- target 1) 'before old
                   'minimum (third input) 'votes votes 'published nil)))
```

## Publish under the rule in force at the parent

A new minimum takes effect only after the current quorum approves it.
The decision, policy and closure go into the same batch.

```rbel code
(define-function publication (rows n actor rights p)
  (with (target (record/get p 'revision) old (record/get p 'before))
    (unless (= p (reviewed rows target old)) (error 'invalid-evidence))
    (let evidence (tally rights (record/get p 'votes))
      (when (< (length (record/get evidence 'counted)) (record/get old 'minimum))
        (error 'quorum))
      (list (list (ref-at 'decision n)
              (record/with evidence 'rule old 'authority (record/get rights 'version)
                'revision target 'parent (- n 1) 'publisher actor 'result 'accepted))
            (list policy (rule n (record/get p 'minimum)))
            (list (ref-at 'proposal target) (record/with p 'published n))))))
```

## Apply one command

The opening records the complete old rule. Even a replacement with the
same minimum has a different version and makes the proposal stale.

```rbel code
(define-function changes (rows n actor command rights)
  (with (op (first command) target (second command))
    (if (= command '(bootstrap))
        (if (= n 1) (list (list policy (rule n 5)) (list charter rights))
            (error 'already-initialized))
        (and (= op 'revoke) (= 3 (length command)) (get target roles)
             (contains? '(approve publish) (third command)))
        (list (list charter (record/with rights 'version n
                   'revoked (prepend (record/get rights 'revoked) (rest command)))))
        (let old (value rows policy)
          (if (and (= op 'propose) (= 3 (length command))
                   (integer? (third command)) (> (third command) 0)
                   (not (= (third command) (record/get old 'minimum))))
              (do (unless (= target (record/get old 'version)) (error 'stale))
                  (list (list (ref-at 'proposal n)
                    (record/create 'revision n 'base (- n 1) 'before old
                      'minimum (third command) 'votes nil 'published nil))))
              (and (contains? '(approve publish) op) (= 2 (length command)) (integer? target))
              (with (ref (ref-at 'proposal target) p (value rows ref) votes (record/get p 'votes))
                (when (record/get p 'published) (error 'closed))
                (unless (= old (record/get p 'before)) (error 'stale))
                (if (= op 'approve)
                    (list (list ref (record/with p 'votes (append votes (list (list actor n))))))
                    (publication rows n actor rights p)))
              (error 'invalid-command))))))
(define-function receipt (actor id) (list 'office 'request actor id))
(define-function plan (rows n actor id command)
  (with (rights (if (= n 1) (record/create 'version 1 'grants grants 'revoked nil)
                     (value rows charter))
         key (receipt actor id))
    (unless (allowed rights actor (first command)) (error 'permission-denied))
    (when (get key rows) (error 'id-reuse))
    (let edits (changes rows n actor command rights)
      (map (append
             (list (list (ref-at 'invocation n)
                     (record/create 'caller actor 'request id 'command command 'parent (- n 1)
                       'outcome 'completed 'writes (map edits first)))
                   (list key (list command n))) edits)
           (function ((ref data)) (list ref n audience data))))))
```

## Stage a single checkpoint

This local host mirrors the private adapter in
[the directory](../teamworkloop/directory.rbel.md). The stage writer runs
before the draft advances. The shared writer retries the whole submission
on a stale parent. A successful retry only reads the existing receipt.
It requires current read access even if the charter has revoked publication.

```rbel code
(define-function commit--checkpoint (instance checkpoint records sends)
  (with (cell (second instance)
          before (bel/car cell)
          after (list checkpoint (append records (second before)) sends))
    (when (bel/cdr cell) ((second cell) checkpoint records sends (third before)))
    (bel/xar cell after)))
(define-function submit (session id command)
  (with (binding (cwr/authorize--operation session (first command) (cwr/get--session-grants session))
         actor (first binding) graph (second binding) state (cwr/get--graph-state graph)
         rows (second state) key (receipt actor id) n (+ 1 (first state)))
    (if (get key rows)
        (let (prior at) (cwr/read--resource session key)
          (if (= command prior) at (error 'id-reuse)))
        (do (commit--checkpoint graph n (plan rows n actor id command) (third state))
            n))))
(export fresh)
(export revision)
(export policy)
(export submit)
```

## Explain without resubmitting

For this small graph replay every authorized command up to K against
the reconstructed prefix. Compare the complete checkpoint, including
the audience and retry key. No stored count or accepted flag is an input.

```rbel code
(define-function visible (session ref at)
  (let grants-now (cwr/get--session-grants session)
    (cwr/read--resource session ref grants-now)
    (let version (cwr/read--resource-version session ref at grants-now)
      (unless (= at (record/get version 'version_ref)) (error 'missing-version))
      (record/get version 'data))))
(define-function verify (session k)
  (try problem
    (with (graph (second (cwr/resolve--session session))
           state (cwr/get--graph-state graph) history (second state)
           rows nil n 1)
      (unless (and (integer? k) (<= 1 k (first state))) (error 'invalid-target))
      (while (<= n k)
        (with (job (visible session (ref-at 'invocation n) n)
               expected (plan rows n (record/get job 'caller) (record/get job 'request)
                              (record/get job 'command))
               actual (filter history (function (row) (= n (second row)))))
          (each row (rest expected) (visible session (first row) n))
          (unless (= actual expected) (error 'inconsistent-history))
          (set rows (append expected rows) n (+ 1 n))))
      (let decision (value rows (ref-at 'decision k))
        (record/with decision 'commit k 'after (value rows policy)
          'authority_record (value rows charter)
          'proposal (value rows (ref-at 'proposal (record/get decision 'revision)))
          'invocation (value rows (ref-at 'invocation k)))))
    'unverified problem))
(export verify)
```
