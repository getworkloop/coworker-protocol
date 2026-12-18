# Private fn expansion profile

Three serial samples on merged `2eaf829` passed 39 expectations across 13 cases. The direct one-symbol cases prepare the actual closure and its operands before timing and execute the private transformer through the normal VM call boundary. Wrapped cases also verify output shape and identity of the original body and parameter values during setup.

| Private call | Median | Range |
|---|---:|---:|
| Direct `host-expand-pattern-fn` | 0.793 µs | 0.792–0.825 µs |
| Direct compiled `bootstrap-expand-fn` | 0.316 µs | 0.314–0.320 µs |
| Wrapped host transformer on two simple parameters | 1.083 µs | 1.075–1.092 µs |
| Wrapped host transformer on a destructuring parameter | 40.593 µs | 40.362–40.818 µs |

The compiled control implements the simple arm selected after parameter validation. Its time provides a comparison for repeated simple calls. All cases meet 1 ms individually. The [original move counts](../main-2eaf829-vm-counts/findings.md) motivate measuring a guarded change on the real workload. [All samples and ranges](results/summary.tsv)

The Python generator emitted the unchanged Bel body with live fallback calls for the complex arm. The output establishes emitter coverage. A production trial needs a dependency guard for the canonical parameter classifier and expansion helper, plus a decline before unsupported inputs reach the complex arm. That arm can invoke rebound helpers before constructing its result. Keep those effects and the original operand identities and allocation behavior in the VM fallback. [Generator-only trial](generator-only.patch)
