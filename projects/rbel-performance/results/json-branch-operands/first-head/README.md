# Reject the first branch revision

Four additional tests failed on [83bc3b64](coldbranch.txt).
After another evaluator wrote to a shared pair, a cold primitive
call saw a new conditional arm too soon. A declined primitive
also filled a private resolution cache and missed an edit to
the operator table. The branch and nested argument paths both
exhibited each error. All four tests passed on [07ff4846](coldmain.txt).
The [guarded prototype](coldfix.txt) passed the same four and
the nine existing related checks. The [snapshot](snapshot.json)
identifies all three test trees. See public_dispatch_edit_tests
in aot.rs for the permanent cases.

Keep the [original measurements](measurement.md), [suite](suite.txt)
and [primary confirmation](confirm.jsonl) for investigation.
This revision never received certification. Its numerical gates
passed. Against moving main the apply-or repeat added 25 ns.
Against the frozen baseline first-row lookup added 229 ns. The
[repeated cases](work.rbel.md) include 8,000 calls of each. See
[the moving comparison](base215-totals.json) and [the fixed
comparison](base213-totals.json). Neither timing explains or
justifies the behavior change. Discard this revision.
