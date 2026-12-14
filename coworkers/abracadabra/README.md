# Abracadabra coworker

This graph accepts conversation messages and proposes concrete requested work
for a person to review. It returns a JSON array of objects with title,
category, timestamp, speaker, quote, detail, and confidence. Category is one
of investigation, interface, code, or operations; an empty array means no new
proposal. Hosts translate the result to their own formats.

[The graph](abracadabra-graph.rbel.md) declares the coworkers and conversation.
[The local host](host.rbel.md) opens a conversation and sends messages.
The earlier [prototype](proposal-prototype.rbel.md) remains as a reference.
[The worker](worker.rbel.md) keeps one in-memory graph per conversation.
Live Codex proposals are pending. The host can still use Apple or a supplied model function.
Graph recovery after restart is not implemented.
