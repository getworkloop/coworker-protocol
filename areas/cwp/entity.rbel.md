# Entity paths and read access

An entity path shows how records in a graph connect. Before sharing a
path, a reviewer needs to know whether everyone who will see it can
read every entity and link along the way. Even a partial answer could
reveal a private connection.

`trace-path` returns the full path only when the reviewer and the entire
audience have that access.

The [conversation and message types](conversation.rbel.md) give an executable
definition of the relationship between a conversation and its messages.

## What connects the request to the objective?

In the [scheduling walkthrough](cwp.rbel.md#why-are-we-working), the team
wants everyone to take part in planning. Finding a time everyone can
attend serves that objective. The team uses `#planning` to arrange the
meeting.

A reviewer wants to show a teammate how a request for a 30-minute
meeting in `#planning` serves the team objective. Both can read the
request. Can the reviewer also share the objective?

The example names four entities. `planning` is the
objective, `scheduling` is the intent, `room` is the conversation in
`#planning`, and `request` is the original message. Each arrow points
from the source of a link to its target.

```text
planning ◀──parent── scheduling ◀──advances── room ──contains──▶ request
```

Starting at the request, the reviewer follows `contains` backward to
find the conversation. The [advances link](intent-links.rbel.md) leads
from that conversation to the scheduling intent. Its `parent` is the
planning objective. The same links also let the reviewer start with
the objective and find the original request.

## How the reviewer checks a path

The caller supplies a session, the audience, a starting entity and a
list of steps. Each step names a link and the direction to follow.
`trace-path` checks that each link starts or ends at the current entity
and connects the right kinds of entities. For example, a conversation
can advance an intent. Only another intent can be its parent.

The runtime checks the reviewer’s permission to read resources first.
The function then reads every record at the same graph position.
`read-visible` returns the record’s data only when the reviewer and
all recipients can read it. If a step fails, the path becomes `nil`.

```rbel code
(namespace nil)
(require "~cwr")
(define-function trace-path (session audience start steps)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         root (record/get (first graph) 'ref)
         at (first (cwr/get--graph-state graph))
         read-visible (function (ref)
           (when (and (pair? ref) (= root (first ref)))
             (let row (safe (cwr/read--record graph actor ref at))
               (when (and row (all? audience (function (reader) (contains? (third row) reader))))
                 (third (rest row))))))
         path (list start))
    (when (and audience (read-visible start))
      (each (edge direction) steps
        (let data (and path (read-visible edge))
          (set path
            (when data
              (with (source (record/get data 'source)
                     target (record/get data 'target)
                     forward? (= direction 'forward)
                     next (if forward? target source))
                (when (and (contains? '(forward reverse) direction)
                           (= (first path) (if forward? source target))
                           (read-visible next)
                           (contains? '((intent parent intent)
                                        (intent advances intent)
                                        (conversation advances intent)
                                        (conversation contains message))
                                      (list (second source) (second edge) (second target))))
                  (prepend path next)))))))
      (reverse path))))
```

## The planning conversation

Each entity and link has a short reference. In RBel,
the quote in `'(demo message 11)` makes the list a value. Its three
parts identify the graph, the kind of record and its local number.
The audience includes the reviewer and one team member.

```rbel code
(set planning '(demo intent 1) scheduling '(demo intent 2)
     room '(demo conversation 10) request '(demo message 11)
     parent '(demo parent 3) work '(demo advances 4) post '(demo contains 5)
     audience '(reviewer member))
(define-function link/create (source target)
  (record/create 'source source 'target target))
```

Both readers can see the planning request and its links. The last four
records add an invalid relationship, a private link and a private
message. Only the reviewer has the `inspect` grant needed to check a path.

```rbel code
(set graph (cwr/initialize--graph
  (record/create 'ref 'demo 'runtime_ref 'local 'bindings '((reviewer worker) (member client))
    'grants '((inspect reviewer (read-resource)))
    'resources (list
      (list planning '((outcome "Include everyone in planning")) audience)
      (list scheduling '((outcome "Find a time everyone can attend")) audience)
      (list room '((title "#planning")) audience)
      (list request '((text "Can we meet for 30 minutes next week?")) audience)
      (list parent (link/create scheduling planning) audience)
      (list work (link/create room scheduling) audience)
      (list post (link/create room request) audience)
      (list '(demo parent 6) (link/create room scheduling) audience)
      (list '(demo advances 7) (link/create room scheduling) '(reviewer))
      (list '(demo contains 8) (link/create room '(demo message 9)) audience)
      (list '(demo message 9) '((text "Private")) '(reviewer))))))
(set reviewer (cwr/open--session graph 'reviewer))
(define-function trace (start steps) (trace-path reviewer audience start steps))
```

## From the request to the objective and back

`(trace request up)` calls `trace` with the request and the steps toward
the objective. It returns `request`, `room`, `scheduling` and `planning`
in that order. Starting from the objective reverses the order. With
no steps, the result contains just the starting entity.

```rbel code
(set down (list (list parent 'reverse) (list work 'reverse) (list post 'forward))
     up (list (list post 'reverse) (list work 'forward) (list parent 'forward))
     expected (list planning scheduling room request))
(unless (and (= (trace planning down) expected)
             (= (trace request up) (reverse expected))
             (= (trace scheduling nil) (list scheduling)))
  (error 'broken-trace))
```

## When the reviewer can’t share a path

Links 4 and 7 both connect `room` to `scheduling`. Both readers can see
link 4, but only the reviewer can see link 7. Link 8 shows the other
case. Both readers can see the link, but only the reviewer can read
the message it points to.
In both cases the function returns no path for this audience.

The checks also reject an empty audience, a step in the wrong direction,
a skipped link and an invalid parent. The final check uses the member’s
session. The runtime denies the operation because the member lacks the
grant, and `safe` catches that error.

```rbel code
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

## Run the checks

From the repository root, run the example with an in-memory graph.

```sh
projects/rbel-log/target/debug/rbel-log :memory: areas/cwp/entity.rbel.md
```

A successful run prints `Entity checks passed`.
