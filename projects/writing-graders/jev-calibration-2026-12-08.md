# Jev writing-grader smoke test

On December 8, 2026, the RBel grader sent the two calibration passages through
OpenRouter's Decisions API. The response identified the model as
`typesafe/jev-1.14-20261014`. The [raw output](jev-calibration-2026-12-08.log)
includes the request IDs, probabilities, and usage. One earlier request was
interrupted while RBel formatted its response; these results are from the
subsequent completed run.

| Passage | Reference label | Jev choice | Probabilities: -1 / 0 / +1 |
| --- | --- | --- | --- |
| Adapter cleanup purpose | +1, existing label | +1 | 0.01 / 0.02 / 0.97 |
| Abstract opening | -1, provisional | +1 | 0.31 / 0.30 / 0.39 |

Jev agreed with the existing positive example. It selected +1 for the abstract
opening, but its distribution was nearly split across the three choices; it
reported confidence 0.09. This disagreement is useful to inspect with Randall,
including whether the provisional label and the rubric reflect his judgment.
Two passages and one completed run are not enough to estimate reliability or
set a confidence threshold. Jev did not provide reasons or quoted evidence.

## Direct curl transport

A second run after replacing the Python helper with curl is recorded in the
[curl output](jev-curl-calibration-2026-12-08.log). Jev chose +1 for the
positive passage (probabilities -1 / 0 / +1: 0.02 / 0.02 / 0.96). It chose 0
for the provisional negative passage (0.33 / 0.35 / 0.32), with confidence
0.02. The uncertainty and disagreement with the provisional label remain.

## Two-choice rubric

After removing the 0 option and putting implicit or buried points under −1, a
[new run](jev-binary-calibration-2026-12-08.log) chose +1 for the positive
passage (−1: 0.06, +1: 0.94) and −1 for the provisional negative passage
(−1: 0.65, +1: 0.35). These are a new set of probabilities under a different
rubric, not the earlier three-choice probabilities with 0 removed. The second
label remains provisional.
