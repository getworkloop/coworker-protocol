# Investigate cumulative request-ID printing cost

Frozen 31fdaf43 vs 37ae742a had a 10.68% repeat slowdown
and added 7,875 ns per call. The moving comparison added
3,083 ns at 3.93%. A behavior difference also blocks this
revision. Retain both decisions regardless of the following
diagnostics. Identify whether the printer cost tracks path
placement, cumulative regression or variability. Measure the
original document in five control groups and ten paired
groups per path assignment. Each group has three fresh
process pairs. Consider every sibling. Use the same grouped
diagnostic already collected for main versus frozen #213.
Require the ordinary precheck on any replacement.
