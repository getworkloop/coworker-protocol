# TeamWorkloop

TeamWorkloop installs [Workloop](pack.rbel.md) in one shared graph for
Randall, Justin and Dan. Run the local example from the repository
root with `coworkers/bin/rbel test --dir areas/cwp/workloop teamworkloop`.

```rbel code
(namespace teamworkloop-installation)
(require "pack.rbel.md")
```

## Installation

Randall comes first so he can start the conversation. Including Workloop
under `workloop` gives the graph names like `workloop/randall` and
`workloop/threads`.

```rbel code bind=members
'(randall justin dan)
```

```rbel code bind=pack
(cwp/define--pack
  `((ref ~teamworkloop)
    (includes ((workloop ,(workloop/create--pack members))))))
```

```rbel code
(export pack)
```

```rbel example=teamworkloop-composition
(let assembled (cwp/compose--pack pack)
  (list (record/get assembled 'ref)
        (record/get assembled 'coworkers)
        (record/get assembled 'resources)))
=> (~teamworkloop (workloop/randall workloop/justin workloop/dan)
    ((workloop/threads
       ((data ((action create--conversation)
               (participants (workloop/randall workloop/justin workloop/dan))))
        (readers (workloop/randall))))))
```

## Manual setup

The host names Randall as owner and grants each person permission to
send and read. Only Randall gets the grant to create conversations.
These local sessions simulate provisioned accounts. Loading the pack
creates no accounts or graph.

```rbel code bind=setup
'((ref teamworkloop)
  (runtime_ref local)
  (parameters nil)
  (grants ((host workloop/randall (create--conversation send-message read-resource))
           (justin workloop/justin (send-message read-resource))
           (dan workloop/dan (send-message read-resource))))
  (execution_grants nil))
```

```rbel code
(export setup)
(require "~@/areas/cwr/runtime.rbel.md")

(define-function create--graph (declaration settings)
  (cwr/create--graph declaration 'workloop/randall settings '((rbel-session session nil))))
```

Open the graph with the installation alone. Dan can use his grant
as soon as he opens a session.

```rbel example=teamworkloop-setup
(let graph (create--graph pack setup)
  (cwr/get--session-grants (cwr/open--session graph 'workloop/dan)))
=> (dan)
```

## One message

For this check alone, add a fourth coworker outside Workloop. Give them
a read grant and check it before trying the same message reference
from all four sessions.

```rbel example=teamworkloop-message
(with (trial (cwp/define--pack
              (record/with pack 'coworkers (list (workloop/person 'outsider))))
       grants (append (record/get setup 'grants) '((visitor outsider (read-resource))))
       graph (create--graph trial (record/with setup 'grants grants))
       randall (cwr/open--session graph 'workloop/randall)
       room (cwr/create--conversation randall
              (cwr/get--graph-resource-ref graph 'workloop/threads))
       receipt (cwr/send--message randall room
                 '((send_id "first") (text "Can we meet at ten?"))
                 (cwr/get--session-grants randall))
       message (record/get receipt 'message_ref)
       outsider (cwr/open--session graph 'outsider))
  (cwr/authorize--operation outsider 'read-resource '(visitor))
  (list (map (record/get (cwp/compose--pack pack) 'coworkers)
          (function (name)
            (record/get (cwr/read--resource (cwr/open--session graph name) message) 'text)))
        (try result (cwr/read--resource outsider message) result 'unexpected-access)))
=> (("Can we meet at ten?" "Can we meet at ten?" "Can we meet at ten?")
    resource-unavailable)
```

## Reusing a revision

Today `~teamworkloop` and `~workloop` are symbolic pack names. The
installation includes a local value. We want packs to be ordinary CWP
entities that expose references, so installations can share an immutable
`cwp://entity@rev` dependency or fork it independently. An upgrade should
change that reference while keeping the graph and its history. This
example starts a fresh graph and exercises neither publication nor upgrades.
