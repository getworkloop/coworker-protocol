# CWP runtime

A pack supplies participants and action contracts. A runtime instance
holds the current checkpoint of one graph. Each checkpoint keeps the
records visible at that point and a link to the preceding checkpoint.
References and checkpoints are opaque Bel values in this in-memory host.

```rbel code
(def cwp-runtime (pack)
  (join pack (join nil nil)))

(def cwp-checkpoint (runtime)
  (cdr runtime))

(def cwp-field (key record)
  (if record
      (if (id key (car (car record)))
          (cdr (car record))
          (cwp-field key (cdr record)))))

(def cwp-record (ref records)
  (if records
      (if (id ref (cwp-field 'ref (car records)))
          (car records)
          (cwp-record ref (cdr records)))))

(def cwp-resolve (runtime ref)
  (cwp-record ref (car (cwp-checkpoint runtime))))

(def cwp-owns-checkpoint (checkpoint history)
  (if history
      (if (id checkpoint history) t
          (cwp-owns-checkpoint checkpoint (cdr history)))))

(def cwp-resolve-at (runtime checkpoint ref)
  (if (cwp-owns-checkpoint checkpoint (cwp-checkpoint runtime))
      (cwp-record ref (car checkpoint))
      (err 'unknown-checkpoint)))

(def cwp-commit (runtime kind fields)
  (let ref (list kind)
    (let record (join (join 'ref ref) (join (join 'type kind) fields))
      (let previous (cwp-checkpoint runtime)
        (let committed (xdr runtime (join (join record (car previous)) previous))
          ref)))))
```

Opening a conversation and posting a message add records to the graph.
The runtime checks participants against the pack before recording a message.

```rbel code
(def cwp-member (value values)
  (if values
      (if (id value (car values)) t
          (cwp-member value (cdr values)))))

(def cwp-participants-p (participants known)
  (if participants
      (and (cwp-member (car participants) known)
           (cwp-participants-p (cdr participants) known))
      t))

(def cwp-open (runtime name)
  (cwp-commit runtime 'conversation (list (join 'name name))))

(def cwp-message (runtime conversation author addressees body links)
  (let known (cwp-field 'participants (car runtime))
    (if (no (id 'conversation (cwp-field 'type (cwp-resolve runtime conversation))))
          (err 'unknown-conversation)
        (no (and (cwp-member author known) (cwp-participants-p addressees known)))
          (err 'unknown-participant)
        (cwp-commit runtime 'message
          (join (join 'conversation conversation)
            (join (join 'author author)
              (join (join 'addressees addressees)
                (join (join 'body body) links))))))))

(def cwp-post (runtime conversation author addressees body)
  (cwp-message runtime conversation author addressees body nil))

(def cwp-reply (runtime author addressees reply-to based-on body)
  (let message (cwp-resolve runtime reply-to)
    (let outcome (cwp-resolve runtime based-on)
      (let invocation (cwp-resolve runtime (cwp-field 'invocation outcome))
        (if (and (id 'message (cwp-field 'type message))
                 (id 'outcome (cwp-field 'type outcome))
                 (id reply-to (cwp-field 'trigger invocation)))
            (cwp-message runtime (cwp-field 'conversation message) author addressees body
              (list (join 'reply-to reply-to) (join 'based-on based-on)))
            (err 'invalid-reply-links))))))
```

Action contracts specify required fields and their Bel types. Handler
bindings select the function for a coworker and action. The runtime
records the invocation before calling the handler and commits a
successful outcome after checking its output.

```rbel code
(def cwp-handler (actor action bindings)
  (if bindings
      (let binding (car bindings)
        (if (and (id actor (car binding)) (id action (car (cdr binding))))
            (car (cdr (cdr binding)))
            (cwp-handler actor action (cdr bindings))))))

(def cwp-fields-p (contract fields)
  (if contract
      (let field (car contract)
        (let value (cwp-field (car field) fields)
          (and value (id (cdr field) (type value))
               (cwp-fields-p (cdr contract) fields))))
      t))

(def cwp-invoke (runtime caller actor action input trigger)
  (let pack (car runtime)
    (let contract (cwp-field action (cwp-field 'actions pack))
      (let handler (cwp-handler actor action (cwp-field 'bindings pack))
        (if (no (cwp-participants-p (list caller actor) (cwp-field 'participants pack)))
              (err 'unknown-participant)
            (no (id 'message (cwp-field 'type (cwp-resolve runtime trigger))))
              (err 'unknown-trigger)
            (no (and contract handler))
              (err 'unknown-action)
            (no (cwp-fields-p (cwp-field 'input contract) input))
              (err 'invalid-action-input)
            (let invocation (cwp-commit runtime 'invocation
                   (list (join 'caller caller) (join 'actor actor)
                         (join 'action action) (join 'input input) (join 'trigger trigger)))
              (let output (handler input)
                (if (cwp-fields-p (cwp-field 'output contract) output)
                    (cwp-commit runtime 'outcome
                      (list (join 'invocation invocation) '(status . succeeded)
                            (join 'output output)))
                    (err 'invalid-action-output)))))))))
```
