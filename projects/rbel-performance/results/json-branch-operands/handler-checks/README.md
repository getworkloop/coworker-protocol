# Additional branch comparisons

Each [instrumented test tree](trees.json) compares private
resolution and macro expansion sites reached by the original and
candidate evaluator. The test resets the local clock with an
unrelated write, then uses the [same calls](calls.txt) in both
builds. The larger sample has 49 calls after each of five warmups.
The key prefix records which warmup ran. The paired controls
and times come from separate standard builds of the same
snapshots. The diagnostic module exists only under cfg(test).
Click a trial for the A/A controls and the paired gains for
the corresponding samples.

| Trial | Site differences | True | One field | Full response |
| --- | ---: | ---: | ---: | ---: |
| [formsafe1](formsafe1-noise.jsonl) | [0/17](formsafe1-sites.json) | [34.19% in 5/5](formsafe1-trial.jsonl) | [17.52% in 5/5](formsafe1-trial.jsonl) | [10.18% in 3/3](formsafe1-full.jsonl) |
| [formsafe2](formsafe2-noise.jsonl) | [33/245](formsafe2-sites.json) | [33.94% in 5/5](formsafe2-trial.jsonl) | [17.13% in 5/5](formsafe2-trial.jsonl) | [11.00% in 3/3](formsafe2-full.jsonl) |
| [formsafe3](formsafe3-noise.jsonl) | [0/245](formsafe3-sites.json) | [11.11% in 5/5](formsafe3-trial.jsonl) | [4.77% in 5/5](formsafe3-trial.jsonl) | [3.77% in 3/3](formsafe3-full.jsonl) |

Retain the first two trials to show why a few cold cases alone
were insufficient. The second had 33 differences after partial
warmup. A quoted argument in its own frame, or a pending atom
after an earlier argument, could run an expansion bypassed by
the shortcut. In the final variant the compiler preserves
these frames when needed. Reference verification remains
independent of these discovery measurements.
