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

(def cwp-same-ref (left right)
  (or (id left right)
      (and (id (type left) 'pair)
           (id (type right) 'pair)
           (id (type (car left)) 'char)
           (id (type (car right)) 'char)
           (= left right))))

(def cwp-record (ref records)
  (if records
      (if (cwp-same-ref ref (cwp-field 'ref (car records)))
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

(def cwp-record-path (kind)
  (if (id kind 'message) "/messages/"
      (id kind 'invocation) "/invocations/"
      (id kind 'outcome) "/outcomes/"))

(def cwp-record-ref (runtime kind)
  (let address (cwp-field 'runtime-address (car runtime))
    (let path (cwp-record-path kind)
      (if (and address path)
          (cwp-url-join (car address)
            (cwp-url-join path (cwp-issue-id (cwp-field kind (cdr address)))))
          (list kind)))))

(def cwp-commit (runtime kind fields)
  (let ref (cwp-record-ref runtime kind)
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
                 (cwp-same-ref reply-to (cwp-field 'trigger invocation)))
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

## Address a runtime through its host

The in-memory host issues CWP URLs under its root. A live URL resolves
to the same runtime as its graph advances. A pinned URL uses the
`@checkpoint` suffix on the root and reads the graph state captured when
the URL was issued. Hosted messages, invocations, and outcomes get URLs below the
runtime. Read them directly with `cwp-read`, using a live or pinned
runtime prefix.

```rbel code
(def cwp-host (root)
  (list root (join nil "1") (join nil nil)))

(def cwp-next-id (digits)
  (if (no digits) "1"
      (id (car digits) \9) (join \0 (cwp-next-id (cdr digits)))
      (let remaining (cwp-member-digit (car digits) "0123456789")
        (join (car (cdr remaining)) (cdr digits)))))

(def cwp-member-digit (digit digits)
  (if (id digit (car digits)) digits
      (cwp-member-digit digit (cdr digits))))

(def cwp-host-entry (url entries)
  (if entries
      (if (= url (car (car entries))) (cdr (car entries))
          (cwp-host-entry url (cdr entries)))))

(def cwp-address (host url runtime checkpoint path)
  (let registry (car (cdr (cdr host)))
    (let entry (list url runtime checkpoint path)
      (let updated (xdr registry (join entry (cdr registry)))
        url))))

(def cwp-issue-id (counter)
  (let digits (cdr counter)
    (let updated (xdr counter (cwp-next-id digits))
      digits)))

(def cwp-url-reverse-onto (chars tail)
  (if chars
      (cwp-url-reverse-onto (cdr chars) (join (car chars) tail))
      tail))

(def cwp-url-join (prefix suffix)
  (cwp-url-reverse-onto (cwp-url-reverse-onto prefix nil) suffix))

(def cwp-init (host pack)
  (let path (cwp-url-join "/runtimes/" (cwp-issue-id (car (cdr host))))
    (let url (cwp-url-join "cwp://" (cwp-url-join (car host) path))
      (let address (list url (join 'message (join nil "1"))
                              (join 'invocation (join nil "1"))
                              (join 'outcome (join nil "1")))
        (cwp-address host url
          (cwp-runtime (join (join 'runtime-address address) pack)) nil path)))))

(def cwp-runtime-at (host url)
  (let entry (cwp-host-entry url (cdr (car (cdr (cdr host)))))
    (if (no (car (cdr entry))) (car entry))))

(def cwp-pin (host url)
  (let entry (cwp-host-entry url (cdr (car (cdr (cdr host)))))
    (if (and entry (no (car (cdr entry))))
        (let path (car (cdr (cdr entry)))
          (cwp-address host
            (cwp-url-join "cwp://"
              (cwp-url-join (car host)
                (join \@ (cwp-url-join (cwp-issue-id (car (cdr host))) path))))
            (car entry) (cwp-checkpoint (car entry)) path))
        (err 'unknown-live-runtime))))

(def cwp-read-entry (entry ref)
  (let checkpoint (car (cdr entry))
    (if checkpoint (cwp-resolve-at (car entry) checkpoint ref)
        (cwp-resolve (car entry) ref))))

(def cwp-url-tail (prefix url)
  (if (no prefix) url
      (and url (id (car prefix) (car url)))
        (cwp-url-tail (cdr prefix) (cdr url))))

(def cwp-read-resource (url entries)
  (if entries
      (let entry (car entries)
        (let suffix (cwp-url-tail (car entry) url)
          (if (id (car suffix) \/)
              (let addressed (cdr entry)
                (let address (cwp-field 'runtime-address (car (car addressed)))
                  (cwp-read-entry addressed
                    (if (car (cdr addressed))
                        (cwp-url-join (car address) suffix)
                        url))))
              (cwp-read-resource url (cdr entries)))))))

(def cwp-read (host url . refs)
  (let entries (cdr (car (cdr (cdr host))))
    (if refs
        (let entry (cwp-host-entry url entries)
          (if entry (cwp-read-entry entry (car refs))))
        (cwp-read-resource url entries))))
```
