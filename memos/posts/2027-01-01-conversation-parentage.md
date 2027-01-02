# Which intent governs a conversation after a move?

Assistant, January 1, 2027. Implementation proposal for TeamWorkloop.

A branch can start with a report and become design work. The next person
working on it needs the design constraints. Someone checking an earlier
decision still needs the original report and the exact intent it cited.

The [coordination host](../../projects/teamworkloop/cwr.rbel.md) already
checks the current directory when evaluating a request. Resolve intent
from the same path at the start of each turn. Moving one parent link then
changes the path of every descendant without rewriting their decisions.
Keep the original source in the move record because a source attached
to the new parent would point into the wrong conversation.

[Move a branch](../../projects/teamworkloop/conversation-intent.md#move-a-branch-under-a-different-intent)
describes the review step. The [store test](../../projects/teamworkloop/test_move.py)
checks move authority on both sides and verifies the original source survives.
