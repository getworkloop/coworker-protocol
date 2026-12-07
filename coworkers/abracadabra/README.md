# Abracadabra coworker

This graph accepts conversation messages and proposes concrete requested work
for a person to review. It returns a JSON array of objects with title,
category, timestamp, speaker, quote, detail, and confidence. Category is one
of investigation, interface, code, or operations; an empty array means no new
proposal. Hosts translate the result to their own formats.

Load [the graph](proposal.rbel.md) to open a conversation and send messages.
[The worker](worker.rbel.md) keeps one in-memory graph per conversation.
Codex must be signed in. Graph recovery after restart is not implemented.
