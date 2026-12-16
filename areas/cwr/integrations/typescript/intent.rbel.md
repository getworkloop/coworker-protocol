# Use CWR conversations from TypeScript

An application needs to know who replied and which message prompted the
reply. Returning the assistant’s final text alone loses both facts.

The [TypeScript API](mod.ts) lets callers load a pack, open or create a
conversation, read history, send text and observe replies. A receipt tells
the caller that CWR recorded the post. The reply can arrive later.
The [runtime](../../runtime.rbel.md) checks grants and dispatches work.

Subscribe before sending two messages to [Hello Assistant](../../scenarios/hello-assistant.rbel.md).
Compare the stream with a fresh history read. Each reply should appear once
with its author and a link to the message that prompted it. The [tests](test.ts)
also check that CWR rejects unauthorized operations.
