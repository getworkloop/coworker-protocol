# Keep both rejected revisions of the branch trial

The [original exploration](discovery/README.md) led to
[draft #216](https://github.com/getworkloop/coworker-protocol/pull/216).
The [first head](first-head/README.md) failed four additional
shared-edit cases. The [second head](second-head/README.md)
failed two further cases and a repeat against the frozen
reference. Neither was certified.

The [last isolated variant](handler-checks/README.md) matched
main in all 245 cache comparisons but missed the one-field
discovery threshold. Set the entire change aside. The
[tooling baseline](tooling-baseline/README.md) remains the
starting point on 07ff4846.
