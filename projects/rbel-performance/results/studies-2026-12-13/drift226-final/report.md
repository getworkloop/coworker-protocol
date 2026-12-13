# Clean main drift review

Clean `0894e64784a8951dc9c5096879be98a4f31fe994` and accepted `96415523b46a5fbcf2953cbdf698386d8c7a5f5d` share tree `8d0419b518d870eaee97d89b31be22e485ae3945`. Previous main was `5a6a409d6f8260f34880e630ec2b98c9e29b64db`.

The original five clean samples remain separate. Positive changes mean slower. Paired changes use ten pairs per placement. The combined column excludes A/A.

Automatic selection.

## Against the accepted candidate

61 of 61 medians increased. 4 triggered investigation. Repeated 6 documents.

| Case | Clean ms | Initial | A/A variation | Direct | Swapped | Combined |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `json-decode-notification` | 2.253166 | +3.61% | 8.97% | +2.69% | +3.02% | +2.69% |
| `decode-nested` | 2.468542 | +10.16% | 12.34% | +5.76% | -5.06% | -2.69% |
| `decode-width-1-properties` | 2.240041 | +10.01% | 18.89% | +2.05% | -2.11% | +1.21% |
| `decode-width-2-properties` | 3.150792 | +14.16% | 11.48% | -2.38% | -2.52% | -2.38% |
| `decode-width-8` | 3.216792 | +10.76% | 1.55% | -4.14% | +5.81% | +0.97% |
| `codex-thread-start-decode-plain` | 32.045250 | +9.81% | 1.73% | +2.86% | -0.70% | +0.44% |
| `codex-thread-start-decode` | 31.199625 | +6.65% | 2.70% | +2.56% | +2.30% | +2.33% |

## Against the previous clean main

41 of 61 medians increased. 1 triggered investigation. Repeated 1 document.

| Case | Clean ms | Initial | A/A variation | Direct | Swapped | Combined |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `json-decode-notification` | 2.253166 | -2.34% | — | — | — | — |
| `decode-width-2-properties` | 3.150792 | +11.39% | 7.40% | -6.35% | -4.85% | -5.34% |
| `codex-thread-start-decode-plain` | 32.045250 | -16.22% | — | — | — | — |
| `codex-thread-start-decode` | 31.199625 | -20.12% | — | — | — | — |

See `initial.json` and `summary.json` for all documents, ranges and sibling cases.

No target loss or repeat slowdown over 10% detected. Review A/A variation and both placements.
