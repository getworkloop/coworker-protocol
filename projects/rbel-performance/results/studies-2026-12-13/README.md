# December 13 study reports

[Archive index](../../archive-2026-12-13.md) · [Afternoon report](../../after-work-report-2026-12-13-afternoon.md) · [Summary tables and methods](../json-decode-2026-12-13-afternoon/README.md)

Read the M4 Max results for acceptance decisions. The M2 Max Studio studies informed experiment selection. Their intervals overlap and use different clocks. Adding those estimates would overstate the available improvement.

## Candidate and regression review

| Question | Evidence |
| --- | --- |
| Could a smaller version of #227 succeed? | [Discovery on #229](core-discovery-229/REPORT.md) |
| Why did verification stop? | [Prechecks, repeated comparisons and caller checks](verify-229/REPORT.md) with [all pairs](verify-229/pairs.tsv) |
| Did the regressions also appear on clean builds? | [#230 attribution study](attribution-230/REPORT.md), [paired measurements](attribution-230/analysis/pairs.tsv) and [summaries](attribution-230/analysis/summary.tsv) |

## Studio discovery

| Question | Study |
| --- | --- |
| What work do call groups discard? | [Call groups](fold-228/REPORT.md) |
| What does an unsuccessful fast path cost? | [Library dispatch](fast-library-228/REPORT.md) |
| What consumes each result? | [Successful calls and consumers](consumer-229/REPORT.md) |
| How often do we repeat setup? | [Compilation and validation](preparation-229/REPORT.md) |
| What work could cross recursive calls? | [Traversal analysis](traversals-229/REPORT.md) |
| Could general loops help numeric input? | [Predicates and loops](numeric-230/REPORT.md) |
| How much time involves another evaluator entry? | [Reentry analysis](reentry-229/REPORT.md) and [comparison](reentry-229/comparison.tsv) |

## Tooling and controls

- Caller review for [#225](callers225-final/report.md) and [#226](callers226-final/report.md). Clean build drift for [#225](drift225-final/report.md) and [#226](drift226-final/report.md).
- [Sample classifier comparison](sample-post-226/comparison.json) and [terminal shutdown study](pty-study-229/REPORT.md).
- [Caller precheck audit](caller-precheck-229/audit.json) and the [original nine targets on #230](focus-summary-230/comparison.md).

## Reading the records

The reports retain original findings, including decisions later revisited. The source worktrees are [listed with the afternoon tables](../json-decode-2026-12-13-afternoon/README.md#where-the-larger-records-remain). Links point to the archived copies where available. Directory links may contain selected files. The archive includes reported measurements, plans, summaries, comparison tables and supporting text logs. Local-only references identify omitted implementation files, large trace bundles and other scratch material.

Home paths are abbreviated and process lists, battery IDs and terminal formatting have been removed from archived diagnostics. One terminal transcript contains replacement characters for undecodable bytes. Original hashes refer to the source artifacts. Use the archived tables for review and the original captures for byte-level reproduction.
