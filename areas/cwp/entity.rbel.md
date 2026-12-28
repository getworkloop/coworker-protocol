# Can we trace a planning request to its purpose?

In the [protocol walkthrough](cwp.rbel.md#why-are-we-working), the team
wants everyone to take part in planning. Start at that objective, find
the narrower scheduling intent and follow its supporting conversation
to the request for a 30-minute meeting. Then walk back from the request.

```text
Scheduling ──parent────▶ Planning
#planning  ──advances──▶ Scheduling
#planning  ──contains──▶ Request
```

The first two steps down follow arrows backward. The last follows the
arrow forward. The private examples below change one reader at a time
to show how a visible conversation can still have a hidden contribution
or message.

## Check a proposed path

The host supplies a session, the full answer audience and candidate steps
at one graph position. Each step names an edge ref and traversal direction.
Use graph-local typed keys here. The numbers are fixture aliases for stable
refs. For [advances](intent-links.rbel.md), source and target correspond
to work_ref and intent_ref. This check uses a common in-memory edge shape.
Return the whole path only if the actor and every recipient can read every
endpoint and edge. Never expose a partial path on failure.

Run `projects/rbel-log/target/debug/rbel-log :memory: areas/cwp/entity.rbel.md`
from the repository root.

```rbel code
(namespace nil)
(require "~cwr")
(define-function trace-path (session audience start steps)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         root (record/get (first graph) 'ref)
         at (first (cwr/get--graph-state graph))
         visible (function (ref)
           (when (and (pair? ref) (= root (first ref)))
             (let row (safe (cwr/read--record graph actor ref at))
               (when (and row (all? audience (function (reader) (contains? (third row) reader))))
                 (third (rest row))))))
         path (list start))
    (when (and audience (visible start))
      (each (edge direction) steps
        (let data (and path (visible edge))
          (set path
            (when data
              (with (src (record/get data 'source)
                     dst (record/get data 'target)
                     forward (= direction 'forward)
                     next (if forward dst src))
                (when (and (contains? '(forward reverse) direction)
                           (= (first path) (if forward src dst))
                           (visible next)
                           (contains? '((intent parent intent)
                                        (intent advances intent)
                                        (conversation advances intent)
                                        (conversation contains message))
                                      (list (second src) (second edge) (second dst))))
                  (prepend path next)))))))
      (reverse path))))
```

## Trace the same work both ways

```rbel code
(set planning '(demo intent 1) scheduling '(demo intent 2)
     room '(demo conversation 10) request '(demo message 11)
     parent '(demo parent 3) work '(demo advances 4) post '(demo contains 5)
     audience '(reviewer member))
(define-function link (src dst) (record/create 'source src 'target dst))
(set graph (cwr/initialize--graph
  (record/create 'ref 'demo 'runtime_ref 'local 'bindings '((reviewer worker) (member client))
    'grants '((inspect reviewer (read-resource)))
    'resources (list
      (list planning '((outcome "Include everyone in planning")) audience)
      (list scheduling '((outcome "Find a time everyone can attend")) audience)
      (list room '((title "#planning")) audience)
      (list request '((text "Can we meet for 30 minutes next week?")) audience)
      (list parent (link scheduling planning) audience)
      (list work (link room scheduling) audience)
      (list post (link room request) audience)
      (list '(demo parent 6) (link room scheduling) audience)
      (list '(demo advances 7) (link room scheduling) '(reviewer))
      (list '(demo contains 8) (link room '(demo message 9)) audience)
      (list '(demo message 9) '((text "Private")) '(reviewer))))))
(set reviewer (cwr/open--session graph 'reviewer))
(define-function trace (start steps) (trace-path reviewer audience start steps))
(set down (list (list parent 'reverse) (list work 'reverse) (list post 'forward))
     up (list (list post 'reverse) (list work 'forward) (list parent 'forward))
     expected (list planning scheduling room request))
(unless (and (= (trace planning down) expected)
             (= (trace request up) (reverse expected))
             (= (trace scheduling nil) (list scheduling)))
  (error 'broken-trace))
(when (or (trace-path reviewer nil planning down)
          (trace planning (list (list parent 'forward)))
          (trace planning (list (first down) (third down)))
          (trace room '(((demo parent 6) forward)))
          (trace room '(((demo advances 7) forward)))
          (trace planning (list (first down) (second down) '((demo contains 8) forward)))
          (safe (trace-path (cwr/open--session graph 'member) audience planning down)))
  (error 'unexpected-path))
(rbel/write-text "Entity checks passed" rbel/stdout)
```
