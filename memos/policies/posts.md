# When to write a post

Did we learn or decide something that would help a future coworker make
a choice? Write down the reason while the evidence and alternatives are
still easy to find.

## What deserves a post

Include a dated post when changing a shared outcome, an important
constraint, a guarantee people rely on or how coworkers should work.
A discovery can also deserve a post when it changes what someone would
try next, even if the experiment ends without a code change.

For example, tuning how much work an evaluator does in a turn usually
needs only a test and a commit message. Deciding which parts of that
turn a program can depend on deserved
[a post about RBel scheduling](../posts/2027-01-01-strategic-precision-tactical-ambiguity.md).
Routine edits need no post. One decision can span several PRs. Link the
same account from each.

## Where it belongs

Update the current intent, policy, code or examples in the same change.
Keep those sources usable on their own. A post explains how we reached
a decision. It grants no authority and creates no approval step.

Keep shared, public history in [memos/posts](../posts/README.md).
Keep private discussions, working notes and raw runs with the work in
the graph, following the [project records policy](parcam.md#project-records).
Use evidence that readers of this public repository can access. If the
reason cannot be shared safely, keep the account with its original audience.

## How to publish

1. Start with the [post template](../../resources/templates/POST.md).
   Name the file `memos/posts/YYYY-MM-DD-short-title.md` using the date
   of the decision or discovery. Name the author. Distinguish when the
   decision happened from when the account reached `main`.
2. Tell the story to someone who missed the conversation. What did we
   observe? Which choice did it change? Distinguish what happened from
   what we expect. Link the evidence and the current guidance.
3. Add the post to the [index](../posts/README.md), newest first. Link
   back from the affected intent’s Appendix or the document a coworker
   would consult next. Check that a reader can follow both directions.

Preserve what was known at the time. Date corrections visibly. If the
decision changes later, update the current guidance and link the earlier
and later posts to each other.
