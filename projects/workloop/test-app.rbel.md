# Open the application

Run from the repository root with the #884 reader.

```sh
coworkers/bin/rbel test --dir projects/workloop workloop-application workloop-controls
```

The publisher and reader share a graph. Only the publisher receives
write authority. The reader resolves the entrypoint through CWR.

```rbel example=workloop-application
(do
  (require "app.rbel.md")
  (set people (map '(publisher visitor)
                (function (person)
                  (cwp/define--coworker
                    (record/create 'ref person 'integrations (list (list person 'local 'session))
                                   'default_integration person))))
       publication (record/with (record/with workloop/pack 'coworkers people)
                               'capabilities '(read-resource write-entities define-entities))
       graph (cwr/create--graph publication 'publisher
               '((ref catalog) (runtime_ref local)
                 (grants ((publish publisher (read-resource write-entities define-entities))
                          (open visitor (read-resource)))))
               '((local session nil)))
       writer (cwr/open--session graph 'publisher)
       reader (cwr/open--session graph 'visitor))
  (workloop/publish writer '(publisher visitor) '(publish))
  (= workloop/application
     (record/get (cwr/read--entity-path reader 'cwp://01950000-0000-7000-8000-000000000100 '(open)) 'data)))
=> t

(do
  (set message '((author_ref visitor) (message_ref (demo message 1)) (text "Friday?"))
       reply '((author_ref coworker) (message_ref (demo message 2)) (text "Rehearse.")))
  (list (workloop/activation message) (workloop/activation reply)))
=> (((intent answer-personal-message) (revision 1) (message_ref (demo message 1))) nil)

(first (json/decode (workloop/json (workloop/root nil nil t nil))))
=> "bfds/Page"

(first (json/decode (workloop/json (workloop/root (list message reply) nil nil 'exhausted))))
=> "bfds/Page"
```

## Interaction states

Inspect the rendered values before transport. An inaccessible objective
must not leave a sidebar entry or an orphaned action. Check the draft key
on both routes to send and distinguish reply status from the sender.

```rbel example=workloop-controls
(do
  (require "app.rbel.md")
  (set initial (workloop/root nil nil t nil)
       composer (last (third initial))
       input (second (first (third composer)))
       button (second (last (third (last (third composer))))))
  (list (record/get (second initial) 'sidebar)
        (record/get input 'field) (record/get input 'autoFocus)
        (record/get input 'onSubmit) (record/get button 'onClick)
        (record/get button 'field) (record/get button 'pendingLabel)))
=> (nil "draft" t "send" "send" "draft" "Sending…")

(do
  (set posted '(((message_ref (demo message 1)) (author_ref visitor)
                 (text "Friday?") (embed_ref (demo intent 2))))
       pending (workloop/root posted '(nil) t 'pending)
       claimed (workloop/root posted nil nil 'exhausted))
  (define-function account (page) (last (third (first (third page)))))
  (list (record/get (second pending) 'sidebar)
        (map (third (account pending)) (function (action) (record/get (second action) 'capability)))
        (third (account claimed))
        (third (third (third pending)))
        (third (third (third claimed)))))
=> (nil ("passkey.create" "passkey.get") ("Signed in")
    ("Message saved. Your coworker is thinking…")
    ("Message saved. Sponsored replies have run out. You can still send messages and edit your work."))
```
