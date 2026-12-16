# CWP runtime benchmarks

These cases specify runtime operations that the CWP draft still needs to
provide. Once those operations are available, run an optimized RBel binary
with `--benchmark areas/cwp/benchmark.rbel.md`. The runner checks each
expected result before reporting seconds per call.

```rbel code
(namespace nil)
(require "~@/areas/cwr/runtime.rbel.md")
(set cwp/benchmark-pack '((participants player gm roller)))
```

## URL construction

Use the same runtime path with two host lengths. The longer case uses the
host from the Text Adventuring scratchpad. This isolates character-list
concatenation from runtime allocation and registration.

```rbel id=cwp-url-join-short example
(cwp/url-join "local" "/runtimes/1")
=> "local/runtimes/1"
```

```rbel id=cwp-url-join-scratchpad example
(cwp/url-join "local.randalls-macbook-pro" "/runtimes/1")
=> "local.randalls-macbook-pro/runtimes/1"
```

## Runtime creation

The first case constructs an unaddressed runtime with an empty checkpoint.
The second constructs a host, issues its first runtime URL, and registers
the new runtime. Each call uses a fresh host so IDs and registry size stay
constant across validation and timing.

```rbel id=cwp-runtime-create example
(cwp/runtime cwp/benchmark-pack)
=> (((participants player gm roller)) nil)
```

```rbel id=cwp-init-scratchpad-host example
(cwp/init (cwp/host "local.randalls-macbook-pro") cwp/benchmark-pack)
=> "cwp://local.randalls-macbook-pro/runtimes/1"
```
