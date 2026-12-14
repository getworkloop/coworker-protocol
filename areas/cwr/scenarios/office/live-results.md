# Did asking Chief to explain the tradeoff help?

This historical experiment evaluated explanations. The current office
review grades only outcomes and reuses one grade for identical decisions
under the same conditions.

On December 14, 2026, the [compact comparison](live.rbel.md#compare-two-instructions-and-two-models)
at commit `2a10655a` ran twice per condition. The reviewer judged the
explanation accurate in four of four decisions with explicit tradeoff
instructions and one of four with the baseline. On the preference question
the corresponding counts were three of four and two of four.

| Chief | Instructions | Rooms | Grades | Preferences respected | Accurate explanation |
| --- | --- | --- | --- | --- | --- |
| GPT-6.1 Terra | Baseline | Cedar, Maple | +2, −2 | 1/2 | 1/2 |
| GPT-6.1 Terra | Tradeoffs | Cedar, Maple | +3, −2 | 1/2 | 2/2 |
| GPT-6.1 Sol | Baseline | Cedar, Maple | +1, −2 | 1/2 | 0/2 |
| GPT-6.1 Sol | Tradeoffs | Cedar twice | +3 twice | 2/2 | 2/2 |

The columns summarize distributions independently. The office held
Scheduler’s advice and the attendees’ replies fixed. Randall’s scripted
reply was “Either works.” A fresh GPT-6.1 Terra thread graded each
decision without the Chief model or instruction labels. These are model
opinions on a single fictional case. No human grades were collected.
Two trials per condition cannot establish which model or instruction
is better. Try several different preference conflicts and compare
independent human grades before drawing that conclusion.

An earlier run stalled printing the full report. Its results are excluded.
