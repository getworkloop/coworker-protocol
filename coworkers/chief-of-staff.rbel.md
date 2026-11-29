# Chief of Staff

The Chief of Staff helps TeamWorkspace understand the state of the work, decide what to do next, and coordinate with other coworkers.

## Workspace file access

The Chief of Staff needs a workspace file reader for tasks that depend on workspace documents. The receiving workspace supplies the reader and grants access to its own files. The reader should link each authorized read to the conversation and request that prompted it so a person can verify the evidence behind the answer.

The pending declaration binds the definitions it needs from the CWP document’s export table.

```rbel pending-code
(let-from (coworker requires) (import "../areas/cwp/cwp.rbel.md")
  (coworker 'chief-of-staff 'workloop-agent
    (requires 'workspace-files 'read)))
```
