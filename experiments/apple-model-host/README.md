# Apple model adapter experiment

The [meeting scenario](../../areas/cwr/scenarios/meeting.rbel.md#try-the-live-providers)
can use this Swift host to run a local Apple Foundation Models session.
Choose a distinct conversation key for each session. Sessions live in memory
until the host stops.

On a supported Mac with Apple Intelligence enabled and an SDK that includes
Foundation Models, build the host from the repository root.

```sh
env -u SDKROOT -u DEVELOPER_DIR /usr/bin/xcrun --sdk macosx swiftc -parse-as-library -o /tmp/rbel-apple-model-host experiments/apple-model-host/main.swift
export RBEL_APPLE_HOST=/tmp/rbel-apple-model-host
```

## Check error cleanup

The adapter matches each reply to its request ID. If a turn fails, it stops
the host so a late reply cannot reach the next turn. Run the [cleanup check](error-check.rbel.md)
with the fake host to verify a normal reply, then a mismatched ID, a
timeout and malformed JSON. No model is needed.

```sh
(
  set -e
  for mode in ok wrong-id timeout malformed; do
    APPLE_FAKE_MODE="$mode" RBEL_APPLE_HOST="$PWD/experiments/apple-model-host/fake-host.py" \
      coworkers/bin/rbel experiments/apple-model-host/error-check.rbel.md
  done
)
```
