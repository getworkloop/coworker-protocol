# Len residual cost probes

These fixtures have been prepared without running them. They create no global bindings and perform no mutation. Use the existing `--benchmark` command after the current validation releases the CPU. Each fence requests 100 operations and reports seconds per operation.

The benchmark harness evaluates the first expression of each outer call as its private callable and evaluates all arguments before starting its timer. It also checks the result once before timing. These fixtures therefore prepare numeric inputs, list inputs, captured callables, and composed closures outside the timer unless the named probe deliberately measures construction.

`private-inc-compose.rbel.md` separates these operations.

- `private-inc-N` directly invokes the already prepared private PG `inc` closure on 0, 7, or 31.
- `private-compose-construction` constructs exactly `(compose inc len cdr)` during each operation and reduces its result to a truth value. The two `no` calls are included; it does not invoke the resulting closure.
- `private-precomposed-scalar-N` invokes a composition prepared before timing, using `idfn` stages to separate composition invocation from recursive `len` work.
- `private-construct-and-invoke-scalar-N` constructs and invokes that same scalar composition inside each operation. Compare against the preceding probe to estimate construction overhead.
- `private-precomposed-len-L` invokes an already prepared `(compose inc len cdr)` on a list of length 1, 8, or 32.
- `private-direct-len-step-L` directly evaluates the equivalent `inc`/`len`/`cdr` sequence on the same list shape. Both versions still execute the original recursive PG `len`, including composition construction at deeper levels.

`public-inc-locked.rbel.md` prepares the public `inc` descriptor, argument spine, empty-process machine, and two dynamic-binding frames before timing. Every operation calls the existing private `applyf` on that context. The frames bind `err` to a public handler returning `unexpected-handler` and bind `lock` to `t`. The same stack shape is used for every input and for an identity-closure control. The control measures public parameter binding and return through those frames without numeric work. These cases exclude rebuilding the dynamic bindings or evaluating public source text during each operation. They retain ordinary `applyf`/`applylit` and library-guard work.

From the repository root, with an existing runtime chosen explicitly, run one fixture at a time.

```sh
/path/to/rbel --benchmark /tmp/len-residual-probes/private-inc-compose.rbel.md
/path/to/rbel --benchmark /tmp/len-residual-probes/public-inc-locked.rbel.md
```

Do not compare isolated samples from different runtime builds or assume subtraction gives exact self-time. The useful first distinctions are size dependence of private `inc`, construction versus prepared composition invocation, and private arithmetic versus the prepared public call under identical standard dynamic bindings.

`prepare.py` regenerates both fixtures. No timings or behavioral results are claimed for these files yet.
