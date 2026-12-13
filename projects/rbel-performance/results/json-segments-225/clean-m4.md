# Clean M4 Max public decode history

Each time is the median of five checked calls on the same reference host and build configuration. The schema column uses the complete 1,785-byte response including LF. The last column counts the nine original public cases meeting their individual targets. Changes across these clean snapshots include run-to-run variation. Use the paired comparisons for individual changes.

| Main | Revision | Schema (ms) | Plain (ms) | Notification (ms) | Original cases |
| --- | --- | ---: | ---: | ---: | ---: |
| [#219](https://github.com/getworkloop/coworker-protocol/pull/219) | `69f518f3` | 141.649 | 141.105 | 6.238 | 5/9 |
| [#220](https://github.com/getworkloop/coworker-protocol/pull/220) | `88ef4874` | 135.784 | 138.080 | 6.021 | 5/9 |
| [#221](https://github.com/getworkloop/coworker-protocol/pull/221) | `9dbe072e` | 121.660 | 121.225 | 5.852 | 5/9 |
| [#222](https://github.com/getworkloop/coworker-protocol/pull/222) | `305a843f` | 100.706 | 97.344 | 5.066 | 5/9 |
| [#223](https://github.com/getworkloop/coworker-protocol/pull/223) | `fe5ba05d` | 88.078 | 86.705 | 5.264 | 5/9 |
| [#224](https://github.com/getworkloop/coworker-protocol/pull/224) | `def60fb2` | 47.067 | 46.851 | 2.607 | 5/9 |
| [#225](https://github.com/getworkloop/coworker-protocol/pull/225) | `5a6a409d` | 39.057 | 38.251 | 2.307 | 5/9 |

From #219 to #225, median full response time fell by 102.592 ms (72.43%). That is a 3.63× speedup on this input. The 100 ms checkpoint first passed at #223. [All readings](clean-samples.tsv) include the plain control and the nine original cases.
