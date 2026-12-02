# CWR CLI policy draft

## Invoke

The proposed `cwr invoke` command coordinates an edit in the document-edit walkthrough. It evaluates an explicit fixture grant, dispatches the fixture editor when the grant covers the edit, and records the outcome. The fixture supplies trusted grant data for this exercise. A runtime that acts on real resources must establish the grant's issuer and authority through a trusted source.

### Invocation and grant

Give each invocation its own reference and link it to the original request. Record the caller who submits it, the designated participant who would perform it, the operation, and the resolved target. Supply the grant explicitly. The grant identifies its issuer, grantee, operation, and target.

### Authority and dispatch

Resolve the invocation and grant targets before comparing them. Use the resolved target for the authority check and dispatch. If a binding cannot be resolved, report the error and stop before dispatch.

RBel checks the recorded invocation against the supplied grant before the host calls the editor. The host dispatches only on approval and uses the same participant, operation, and resolved target that RBel checked. A denial ends the attempt before dispatch. An error evaluating the grant also stops dispatch and produces a diagnostic.

### Decision and outcome

Record the authority decision with the invocation reference, the evaluated grant reference, and the verdict. Record the execution outcome separately and link it to the same invocation. An outcome can be denied before dispatch, applied after the editor confirms success, or failed during execution. For an applied edit, report the resulting diff. For a denial or failure, report the reason.

For future runtime verification, use the [document-edit walkthrough intent](../../projects/cwp-launch/document-edit-walkthrough/INTENT.md) to verify the first command.

Record resolved addresses in the trace so readers can follow the links from a different binding context. Include the submitted alias when it helps explain how the runtime resolved it. Give runtime-issued invocation and outcome records addresses beneath the issuing runtime's registered address.
