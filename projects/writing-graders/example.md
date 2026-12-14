# Who sends the file?

A reader choosing a repository file needs to know when its contents leave
their computer. I reviewed the [setup instructions](README.md) against the
[writing intent](INTENT.md) using the [voice and clarity rubrics](rubrics.md).

## Before and after

The original instructions at commit `88ef4874` explained the transfer after
the setup commands. The revised instructions open with it.

| Passage | Active voice v1 | Actor clarity v1 |
| --- | --- | --- |
| The file is sent to OpenRouter | −3 | −3 |
| The review app sends the selected file to OpenRouter. | +3 | +3 |

In the first clause the file receives the action. The surrounding paragraph
names two adapters but leaves the reader to infer which application transmits
the file. The revision names the app, the file, and the recipient at the
point where the reader decides whether to proceed.

## Why two dimensions matter

“Open the URL printed by the server” appeared in the same instructions.
The phrase “printed by the server” uses passive voice (−3) and explicitly
identifies the actor (+2 for an ordinary handoff). A negative voice grade
alone gives no reason to change that phrase. Keep the actor visible when
shortening the sentence.

The assistant selected these excerpts, classified their voice, and assessed
clarity manually. The [local check](test_example.py) runs those voice labels
and clarity labels through the review app’s scoring code. It also compares
“The file is sent by the app” with “It sends the file” in a passage where
two services could be the sender. Voice improves from −3 to +3 while clarity
drops from +3 to −3. Keep the named sender in the revision.

This sample tests the rubric and the edit. It provides
no estimate of Luna’s coverage, Jev’s accuracy, or reader comprehension.
