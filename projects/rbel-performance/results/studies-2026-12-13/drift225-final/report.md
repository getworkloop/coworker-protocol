# Clean main drift review

Clean `5a6a409d6f8260f34880e630ec2b98c9e29b64db` and accepted `56ce59ec23308267c8e51d9c62b440ccb628daf1` share tree `ab1bfcaefd70a6b8c51524a50da8d4007575c464`. Previous main was `def60fb29ff2bc1619bc176a73989346b754afc2`.

The original five clean samples remain separate. Positive changes mean slower. Paired changes use ten pairs per placement. The combined column excludes A/A.

Automatic selection.

## Against the accepted candidate

19 of 61 medians increased. 0 triggered investigation. Repeated 0 documents.

| Case | Clean ms | Initial | A/A variation | Direct | Swapped | Combined |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `json-decode-notification` | 2.307125 | +1.43% | — | — | — | — |
| `codex-thread-start-decode-plain` | 38.250583 | -0.68% | — | — | — | — |
| `codex-thread-start-decode` | 39.057458 | +0.96% | — | — | — | — |

## Against the previous clean main

0 of 61 medians increased. 0 triggered investigation. Repeated 0 documents.

| Case | Clean ms | Initial | A/A variation | Direct | Swapped | Combined |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `json-decode-notification` | 2.307125 | -11.50% | — | — | — | — |
| `codex-thread-start-decode-plain` | 38.250583 | -18.36% | — | — | — | — |
| `codex-thread-start-decode` | 39.057458 | -17.02% | — | — | — | — |

See `initial.json` and `summary.json` for all documents, ranges and sibling cases.

No target loss or slowdown over 10% detected. No paired follow-up was needed.
