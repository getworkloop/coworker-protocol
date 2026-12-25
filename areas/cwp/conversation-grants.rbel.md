# Conversation grants · executable proposal

A branch carries its ancestry. Evaluate the current grants for the
acting recipient against that path. In this prototype the room operator
issues and withdraws grants. A child can introduce authority through a
new grant, subject to every applicable denial. A request never transfers
the caller’s grants. Reading, participating, sending, requesting work and
including an existing participant in a child are separate decisions.

Run from the repository root with
`projects/rbel-log/target/debug/rbel-log :memory: areas/cwp/conversation-grants.rbel.md`.
The [host directory](../../projects/teamworkloop/directory.rbel.md)
supplies the ancestry. [CWP](grants.rbel.md) decides whether the current
rules permit the operation.

```rbel code
(require "areas/cwp/grants.rbel.md")
(require "projects/teamworkloop/directory.rbel.md")
(define-function check (condition) (unless condition (error 'grant-check)))
```

A single calendar scope can allow reading without granting permission to
move an appointment. No conversation directory is involved.

```rbel code
(set calendar '(("allow" "organizer" "calendar" "read")))
(check (cwp/grants/permits? calendar "organizer" '("calendar") "read"))
(check (not (cwp/grants/permits? calendar "organizer" '("calendar") "move")))
```

For a conversation, let the host resolve the path on each request.

```rbel code
(set rooms '((8 "parent" 0) (3 "branch" 8) (9 "leaf" 3) (6 "sibling" 8)))
(set rules '(("allow" "assistant" 8 "send") ("allow" "reviewer" 3 "invoke")))
(define-function allowed? (actor id op)
  (cwp/grants/permits? rules actor (room-store/ancestry rooms id) op))
(check (allowed? "assistant" 9 "send"))
(check (not (allowed? "reviewer" 9 "send")))
(check (allowed? "reviewer" 9 "invoke"))
(check (not (allowed? "reviewer" 6 "invoke")))
(set rules (prepend rules '("deny" "assistant" 3 "send")))
(check (not (allowed? "assistant" 9 "send")))
(check (allowed? "assistant" 6 "send"))
(set rules (rest (rest rules)))
(check (not (allowed? "assistant" 6 "send")))
(check (not (safe (room-store/ancestry '((1 "a" 2) (2 "b" 1)) 1))))
(check (not (safe (room-store/ancestry rooms 99))))
(rbel/write-text "conversation grants passed" rbel/stdout)
```
