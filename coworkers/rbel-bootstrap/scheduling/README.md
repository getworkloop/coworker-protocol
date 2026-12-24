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

## Native symbol reads

A `SymbolRead` owns a private character list. A host may interleave these reads with other requests because conversion uses no program code, callbacks or global bindings. This narrow interface keeps the evaluator alive across requests. General expressions still require exclusive ownership.

```rust
use rbel_host::{RbelHost, SymbolRead, SymbolTurn};
use std::num::NonZeroUsize;

fn main() -> Result<(), String> {
    let mut host = RbelHost::new()?;
    let read = SymbolRead::new(&"x".repeat(4096));
    let SymbolTurn::Suspended(next) = host.resume_symbol(read, NonZeroUsize::MIN)? else {
        panic!("expected more work")
    };
    let mut cleanup = next.cancel();
    assert_eq!(host.eval_value("'bob")?.as_symbol(), Some("bob"));
    while !cleanup.drain_batch() {
        // The host can serve another request here.
    }
    Ok(())
}
```

Preparing the list is synchronous. Each scan dispatch visits up to 256 characters. A final dispatch returns the value. Buffer growth and creating a contiguous symbol can still take time proportional to the output. Normal Bel primitive dispatch also uses this scan in builds with scheduling enabled. Nested evaluation and compiled shortcuts can still finish within one outer dispatch.

Cancellation transfers the remaining private list to a cleanup handle. Each batch releases up to 256 cells. Drain the handle to completion to avoid a synchronous drop of its remaining list. Cancellation of general expressions still discards the whole host.
