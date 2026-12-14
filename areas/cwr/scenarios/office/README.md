# The office

Randall wants half an hour with Dan and Alice. Follow one request from
a message to a confirmed booking, then change who can act and when.

1. [Build the office](pack.rbel.md) — Define coworkers, calendars and shared grants.
2. [Anatomy of a coworker graph](graph-walkthrough.rbel.md) — Create two independent offices from one pack. Follow Chief’s work and see what Randall can read. Grade the confirmed result.
3. [Let Codex play Chief](chief.rbel.md) — Give a model the choice of calendar actions. [Check the choices offline](chief-check.rbel.md).
4. [Give Scheduler a job](scheduler.rbel.md) — Let Scheduler check both calendars under its own grant.
5. [Ask Chief before booking](chief-chat.rbel.md) — Propose a time, pause and confirm. [Check the conversation offline](chief-chat-check.rbel.md).
6. [Who books the meeting?](delegation.rbel.md) — Compare direct booking with a grant for one exact meeting.
7. [What if the opening disappears?](changes.rbel.md) — Change the calendars or withdraw an unused grant.
8. [Grade a proposal](grading.rbel.md) — Compare advice with required review and test authority separately.
9. [Walk the office](facilities.rbel.md) — Compare offices, routes and rooms without publishing desk locations.
10. [Ask everyone once](consultation.rbel.md) — Add the attendees and Facilities to Scheduler’s graph.
11. [Maple or Cedar?](rooms.rbel.md) — Compare the ranking with the recommendation and grade both.
12. [Would Chief choose differently?](experiments.rbel.md) — Regrade one outcome, vary a preference, then repeat the scripted decision 100 times.
13. [Let the coworkers choose](live.rbel.md) — Participate as Randall, grade alongside a reviewer and compare models on the same evidence. [Check offline](live-check.rbel.md).
14. [Would you ship it?](blind.rbel.md) — Save decisions, grade them blind and revisit missed regrets. [Rehearse offline](blind-check.rbel.md).

[Running a company](../company/company.rbel.md) brings this office and
Customer Success into one graph. Chief books a review of a service
outage while the founder retains control of refunds.

Each chapter loads the definitions it needs. Running a later example
starts a fresh graph. The first room example uses scripted replies. The live
chapter runs model turns on demand. Neither reserves a room or books a meeting.

From the repository root in the [development shell](../../../../README.md), run the first booking.

```sh
./coworkers/bin/rbel areas/cwr/scenarios/office/graph-walkthrough.rbel.md
```

The calendars are simulated. The offline checks run locally. Live examples
send the fictional scheduling conversation to Codex and require a signed-in CLI.

Shared names start with `scenarios/office/`. Each document keeps its own
helpers private. Under `(namespace scenarios)`, `(export office/pack)`
shares the pack as `scenarios/office/pack`.
