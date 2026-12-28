# How does work connect to an objective?

An intent has its own graph ref and a desired outcome. A separate relation
says that a narrower intent or a conversation advances it. One record
links the work to the objective in both searches. A conversation can contribute
to two objectives. Creating a branch alone makes no claim about purpose.

The objective keeps its `cwp://<graph>/intents/<uuid>` ref across edits.
A contribution has a separate `cwp://<graph>/advances/<uuid>` ref.
The [registry](../../projects/teamworkloop/uuid_refs.ts) preserves both.
A saved revision of conversation intent still identifies the wording a
decision cited. The objective can outlive the conversation.

This executable proposal uses the [CWR reader](../cwr/discovery.rbel.md).
The host supplies the authenticated session, answer audience and a directory
of relation refs. It has already resolved absolute links to graph-local
typed keys. Only the host sees that directory. A relation grants no access.

## Which links can a reader see?

`intent-links` follows one link at a time from an objective to its
supporting work or from work to the objectives it advances. It checks
the starting resource, the link and the other endpoint at the same graph
position. A result includes a title and ref only when the actor and
every recipient can read all three.

By default the search stops after one hop. With `crawl` set to true,
it follows all reachable visible links. It marks each resource as seen
when it first finds it, starting with the initial resource. Two paths
to the same work yield one result, and a cycle never brings the starting
resource into the results.

The [scheduling example](check-intent-links.rbel.md) supplies a small directory.
This first implementation scans the directory for each reached resource.
It runs against the in-memory CWR graph. It does not install a hosted tool.

```rbel code
(namespace objectives)
(require "~cwr")

(define-function linked-work (link start down)
  (with (work (record/get link 'work_ref)
         goal (record/get link 'intent_ref))
    (when (and (= start (if down goal work))
               (pair? goal) (pair? work)
               (identical? (second goal) 'intent)
               (contains? '(intent conversation) (second work)))
      (if down work goal))))

(define-function intent-links (session audience directory start direction (optional crawl))
  (with ((actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         root (record/get (first graph) 'ref)
         at (first (cwr/get--graph-state graph))
         read (function (ref)
                (when (and (pair? ref) (= (first ref) root))
                  (let row (safe (cwr/read--record graph actor ref at))
                    (when (and row (all? audience (function (reader) (contains? (third row) reader))))
                      (third (rest row))))))
         down (identical? direction 'work)
         pending (list start)
         seen (list start)
         found nil)
    (unless (or down (identical? direction 'objectives)) (error 'invalid-direction))
    (when (and audience (read start) (contains? '(intent conversation) (second start)))
      (while pending
        (let current (first pending)
          (set pending (rest pending))
          (each ref directory
            (when (and (= (first ref) root) (identical? (second ref) 'advances))
              (let link (read ref)
                (let next (and link (linked-work link current down))
                  (when (and next (not (contains? seen next)))
                    (let data (read next)
                      (when data
                        (set seen (prepend seen next)
                             found (prepend found (list next (record/get data 'title))))
                        (when crawl (set pending (append pending (list next))))))))))))))
    (reverse found)))
(export intent-links)
```
