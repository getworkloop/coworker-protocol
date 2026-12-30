# Component acceptance checklist

Use [decisions 35–46](design-decisions.md#components-query-demand-and-navigation)
to review the component kitchen sink in `areas/cwp/memos/task-components.rbel.md`.
The reader worktree at `352b4aef` demonstrates tag expansion and mounted
disclosures with fixture data. The checks below define expected behavior.
Record actual results against the integrated revision separately.

## Author one list and two layouts

- Pass the same tasks through one list with a standard row and a compact
  row. Check that `<row task />` resolves the caller's component, including
  inside a closure. The compact row only selects summary and status.
  Account for any additional reads required by authorization separately.
- Show “Unassigned” for an authorized empty relationship. Omit the label
  when the relationship is hidden. Rendering a button performs no write.
- Let a section forward children and a card list wrap them. Give a page
  named children in its configuration record. Put a failing expression in
  an unused child of each kind. Both renders must succeed.
- Reject nested, duplicate and late state declarations. Mount two instances
  with different initial values and verify their toggles are independent.

## Follow Acme through the application

| Action | Expected presentation | Expected CWR behavior |
| --- | --- | --- |
| Open Projects with Acme, Globex and Initech collapsed | Only headings appear | No backlog reads or listeners solely for hidden rows |
| Expand Acme | Acme alone opens | Activate its authorized backlog |
| Move Acme to second place | Acme stays open | Keep demand on Acme without resubscribing |
| Rename Acme | Heading changes and disclosure stays open | Update relevant dependencies |
| Open task details and select a tab | Details replace Projects | Release Projects demand, retaining other consumers |
| Change the backlog while away | Details stay active | No background refresh for the inactive page |
| Go Back | Acme opens with the current backlog | Reauthorize before displaying rows |
| Go Forward | Restore the detail tab | Release Projects demand again |

Repeat with access withdrawn while away. Verify that a delayed delivery
cannot reveal revoked data. Repeat with another consumer of the same
backlog. Closing the first disclosure preserves the listener. Closing the
last returns the active listener count to baseline.

Try a fresh visit to Projects, a replacement entity at the same position
and two declaration sites for one entity. All should have independent
state. Going Back and then navigating elsewhere discards the abandoned
forward entry.

## Collect evidence

Use the same graph snapshot for eager and demand-driven runs. Record the
revision, fixture size, time to initial readiness, physical row reads,
relationship traversals, active listeners and deliveries at each step.
Check that deferred work can finish later and that moving a bounded
viewport avoids materializing the entire backlog. Distinguish a simulated
history test from browser Back and Forward. A skipped render alone cannot
establish that CWR skipped a read.
