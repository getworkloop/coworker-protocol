# Apple model adapter experiment

This prototype connects the Abracadabra CWR graph to a local Swift
Foundation Models host. The graph accepts a model-turn function; the host
keeps one in-memory Apple model session per conversation key.

Build on a supported Mac with Apple Intelligence enabled and an Apple SDK
that provides FoundationModels:

```sh
env -u SDKROOT -u DEVELOPER_DIR /usr/bin/xcrun --sdk macosx swiftc -parse-as-library -o /tmp/rbel-apple-model-host experiments/apple-model-host/main.swift
RBEL_APPLE_HOST=/tmp/rbel-apple-model-host coworkers/bin/rbel coworkers/abracadabra/apple-probe.rbel.md
coworkers/bin/rbel coworkers/abracadabra/codex-probe.rbel.md
```

On December 7, two Apple graph runs produced a valid first proposal. The
first returned an empty array on the follow-up; the second proposed changing
the heading color, but classified both requests as code rather than interface.
A separate direct host test using different instructions and only the new
message each turn correctly referred to the earlier heading. This does not
isolate the cause of the graph's missed proposal.

The second Apple graph run took 33.20 seconds end to end; its output is in
apple-run.txt. One Codex graph run produced both expected interface proposals
in 38.32 seconds. These are single-run wall times dominated in part by the
existing history serialization cost; they are not model-only benchmarks.
The direct host test's printed timings were captured before reading the
response and are invalid.

This is exploratory, not a production adapter. The host uses text output,
does not implement tools or session recovery, and the graph still sends full
history each turn. Context limits, session recovery, structured output, and app integration need further work.

## Review follow-up

The adapter assigns and checks a distinct ID for each request. On errors it
kills and reaps the host before another request, so a late reply cannot be
consumed by a later turn. Shutdown forcibly stops the helper. Graph assembly
captures the model function and session identity per graph.

`coworkers/bin/rbel coworkers/abracadabra/binding-check.rbel.md` verified two
interleaved graphs kept their own model bindings. The fake host error check
passed for wrong IDs, malformed replies, and a one-second timeout:

```sh
APPLE_FAKE_MODE=wrong-id RBEL_APPLE_HOST="$PWD/experiments/apple-model-host/fake-host.py" coworkers/bin/rbel coworkers/abracadabra/apple-error-check.rbel.md
APPLE_FAKE_MODE=timeout RBEL_APPLE_HOST="$PWD/experiments/apple-model-host/fake-host.py" coworkers/bin/rbel coworkers/abracadabra/apple-error-check.rbel.md
APPLE_FAKE_MODE=malformed RBEL_APPLE_HOST="$PWD/experiments/apple-model-host/fake-host.py" coworkers/bin/rbel coworkers/abracadabra/apple-error-check.rbel.md
```

A live Apple graph run after these changes produced the first proposal but
returned an empty list for the follow-up. Prompt quality, full-history
resending, app integration, tools and session recovery remain open. Different
graphs must supply distinct session identities when using the same provider.

## Host-selected routing experiment

The prototype registers distinct Codex and Apple integrations. The host selects
a graph default; an ordinary response request omits a provider and CWR routes
to that binding. Explicit required integrations continue to select their named
handler. `coworkers/bin/rbel coworkers/abracadabra/routing-check.rbel.md` checks
two interleaved graphs with fake provider functions. This retains the current
mode and action declarations; declarative preferences and adapter-discovered
actions remain future work.

## Integration-specific instructions

The Abracadabra graph gives Apple additional guidance to identify new follow-up
requests. A live two-turn run with those instructions returned both the heading
change and the blue-color follow-up, each categorized as interface. This single
run does not establish reliability or isolate the effect of the instructions.
The routing check verifies that each provider receives its own instructions for
responses and custom actions.
