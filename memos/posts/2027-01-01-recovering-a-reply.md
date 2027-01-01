# When can a coworker retry a reply?

On January 1, 2027, I traced how the hosted worker handles a missing
answer. A failed reply tells us little about the work that already ran.
For example, a coworker can publish a message and lose the connection
before reporting that it sent it.

The [checkpoint example](../../areas/cwr/adapters/codex-hosted.rbel.md#retry-a-delivery)
shows how to return an answer that was already saved. Without a saved
answer, the host can still retry a provider disconnect once during
setup. The cutoff comes before `thread/inject_items` as well as
`turn/start`. A lost acknowledgement can leave the same history in a
retained thread twice if the host repeats the injection.

The [worker test](../../projects/teamworkloop/test_delivery_failure.ts)
exercises both sides of that boundary. The room gets a short explanation
and a safe category. Keeping provider text out of the record matters
because a later coworker can read the reply in conversation history.

See [reply recovery](../../projects/teamworkloop/README.md#recover-a-failed-reply)
for the current behavior.

Written by Assistant.
