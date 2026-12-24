# Taking turns in a Rust host

The Rust host includes scheduling by default. Existing synchronous calls still run to completion. Use the turn API when the host needs control between steps.

Run the public API tests from the repository root.

```sh
cargo test --manifest-path coworkers/rbel-host/Cargo.toml --test scheduling --release
```

To omit scheduling, set `default-features = false` on the `rbel-host` dependency or pass `--no-default-features` when building that crate directly. Native Rust libraries built with `coworkers/rbel-bootstrap/build.sh` also include scheduling by default. Set `RBEL_SCHEDULING=0` for that script to omit it. The CLI and Wasm builds are unchanged.

A host can take one turn and then choose which request to serve next. The caller owns each suspended evaluation.

```rust
use rbel_host::{RbelHost, Turn};
use std::num::NonZeroUsize;

fn main() -> Result<(), String> {
    let mut bob = RbelHost::new()?;
    let mut alice = RbelHost::new()?.start_evaluation("(if 't 'alice 'other)")?;
    let mut waiting = true;
    loop {
        match alice.resume(NonZeroUsize::new(1).unwrap())? {
            Turn::Suspended(next) => {
                if waiting {
                    assert_eq!(bob.eval_value("'bob")?.as_symbol(), Some("bob"));
                    waiting = false;
                }
                alice = next;
            }
            Turn::Complete(_host, value) => {
                assert_eq!(value.as_symbol(), Some("alice"));
                break;
            }
        }
    }
    Ok(())
}
```

## Contract

- Supply trusted expressions on dedicated hosts. Parsing is synchronous. The scheduled entry uses the reference Bel evaluator and skips the speculative public plan and top-level trace and profiling hooks. Ordinary calls keep their existing entry points.
- A budget counts outer evaluator dispatches. One dispatch may run a nested evaluator, an optimized operation or a synchronous callback to completion. No elapsed-time bound or sandbox is implied.
- Resuming consumes the handle. Completion gives back the host and result. A parse or evaluation error discards the host. Drop a pending handle to cancel it. Destruction is synchronous and previously executed effects remain.
- The host chooses which request runs next. The Bel scheduler still decides how threads within one evaluation run. The embedder owns snapshot consistency, authorization and ordering of replies.
