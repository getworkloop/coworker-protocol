# PARCAM policy

Use these folders to give workspace material a home based on how coworkers use it.

- **`projects/`** holds work with a verifiable end state. Use the project's intent to state the outcome and how to verify it.
- **`areas/`** holds ongoing responsibilities. An area matters because something identifiable deteriorates when it goes unattended, even when there is no urgent task. An area can give rise to several projects.
- **`resources/`** holds reusable materials such as templates. Use this folder for artifacts coworkers can apply across work, such as the [INTENT.md template](../../resources/templates/INTENT.md).
- **`coworkers/`** holds coworker intents, invocation instructions, and dedicated launchers. Start a coworker in the narrowest scope it serves, such as a project's own `coworkers/` folder. When sustained use spans multiple scopes, promote it to the nearest shared scope. Use the root folder for workspace-wide use. Authority comes from applicable grants. Keep the coworker's work in the project or area it serves.
- **`archive/`** is a light staging area for material expected to be removed. Use Git history for older tracked material. Keep actively used material in its current home and resolve active references and dependencies before removing archived material.
- **`memos/`** holds written guidance, policies, decisions, and analysis that coworkers consult. The [INTENT.md policy](intent.md) explains how to write and use an intent. Keep [dated accounts of shared decisions](../posts/README.md) in `memos/posts/` following the [post policy](posts.md).

Update affected links when moving material between folders.

## Project records

Keep changing priorities, owners, review notes, handoffs and raw experiment output in the graph workspace outside the checkout. Record the revision and next check in `projects/<name>/STATUS.md`. Keep stable contracts, reusable instructions, executable examples and the fixtures needed to reproduce tests in Git.
