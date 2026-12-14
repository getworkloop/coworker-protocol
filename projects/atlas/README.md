# Atlas grading room

Compare six takes on one subject. Choose any two, select a passage with
the mouse and mark it **Works** or **Falls short**. Keyboard readers can
select text and press Enter. Add a reason if you want to remember why.

## Run a local round

Use Python 3.10 or newer and a current Chrome browser. From the repository
root with [RBel](../../README.md) on your path, run

```sh
python3 projects/atlas/room.py --state "$HOME/atlas-demo.json"
```

Open <http://127.0.0.1:8716/>. The included [fictional example](demo.json)
covers a ferry schedule. To start a different round, supply a new state
path and pass `--samples /path/to/six.json` with the same structure.
Use `RBEL=/path/to/rbel` to select a native executable.

The first launch shuffles the samples once. Restart with the same state
file to resume. Keep that file private and outside the checkout. It holds
the full texts, attribution, marks and choices. The local server serves a
single reader. Stop it with Ctrl+C. No model or network service is needed.

## Find a criterion to try

Choose the same feature and direction on two different takes. Open
**Review marks**. Compare the marked examples and any opposing marks.
Click a quote to see it in context. Edit the proposed question and choose
**Try next round** or **Decline**, or leave it undecided. Only a decision
saves the edited wording. Nothing is published.

[Grading](grades.rbel.md) rebuilds a CWR graph from the saved round on
each change. Each selected passage is a resource with a sample index,
Unicode offsets and exact quote. A CWP grade records +1 or −1 with an
optional comment. Repeated judgments select an editable starter question
from four feature prompts. Other marks remain available for review.
Comments appear beside the evidence. The software does not interpret
free text or infer a universal rule from one entry.

[RBel](room.rbel.md) creates the reader, mark form, evidence and rubric
views. [Python](room.py) serves the page on loopback and saves a round
after RBel accepts it. The [browser bridge](bridge.js) mounts the takes,
maps selections to Unicode positions and restores highlights.

## Check a change

```sh
rbel projects/atlas/test-grades.rbel.md
python3 -B projects/atlas/test_room.py
```

Also try canceling a note, switching takes and following a quote back to
its passage. Verify a reload preserves marks and a declined criterion.
