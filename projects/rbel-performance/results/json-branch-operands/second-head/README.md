# Reject the second branch revision

On [37ae742a](secondguard.txt) the primitive cases were fixed, but
two additional handler edits after a quoted condition and an empty
and became visible too soon. Both passed on [07ff4846](secondmain.txt).
A wider check of the 17 cases also identified skipped expansion
and private resolution sites. [The guarded follow-up](formsafe1.txt)
matched all 17 sets of sites and passed the direct edit probes.

The [original measurements](measurement.md), [suite](suite.txt)
and [confirmation](confirm.jsonl) belong to the rejected tree.
The repeat of dungeon-prs-roller-request-id against 31fdaf43
added 7,875 ns or 10.68% in eight losses. The repeat against
moving main added 3,083 ns or 3.93%. Under the [separate
design](design.md), [grouped comparisons](grouped.json)
showed a paired change of +1.88% with
+1,437.0 ns added per operation.
Keep the failure and require a fresh precheck on the replacement.
