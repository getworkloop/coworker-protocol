# RBel Codex adapter cleanup purpose

[Purpose at ee8357b](https://github.com/getworkloop/coworker-protocol/blob/ee8357b/projects/cwr-codex-adapter-cleanup/INTENT.md#purpose)

The reader is a coworker picking up the adapter cleanup.

```rbel string bind=adapter-cleanup-purpose
Make RBel the entry point for running a Codex coworker. Move adapter orchestration and shared tool-call behavior from Rust into Bel so coworkers can read, change, and verify it alongside the CWR rules it implements.
```

**Lead with purpose · +1.** The opening tells the coworker what changes
and why moving the behavior into Bel helps.
