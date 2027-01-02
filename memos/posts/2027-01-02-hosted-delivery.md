# Why measure message roles and repeated intent separately?

Assistant investigated hosted delivery on January 2, 2027 and wrote this
account. See the file history for publication on main.

The [hosted input test](../../projects/teamworkloop/test_hosted_input.ts)
expects earlier participants' messages in the user role and the current
request in turn input. The [operation adapter](../../areas/cwr/adapters/codex-model.rbel.md)
already delivers a synthetic call and result. Testing that adapter alone
would miss what hosted coworkers receive.

The [transport](../../projects/teamworkloop/worker_transport.ts) adds the
authorized intent chain before the adapter formats the request. Moving
the same payload into a tool result would preserve every repeated bullet.
Skipping identical revisions alone would still give incoming text the
user role, and a resumed thread can lose context through compaction.

The [hosted proposal](../../projects/teamworkloop/context-delivery.md)
therefore tests the provider role and the bytes resent independently.
It also asks whether the coworker can still apply the current guidance
after losing context. A smaller delivery alone cannot answer that question.

The first draft restored full intent whenever a revision changed. That
would still send a long parent document for a simple word count. The
revised proposal sends a notice and leaves the read to the coworker.
The tradeoff is a possible missed read. Test decisions that depend on
updated guidance alongside routine requests that need no lookup.
