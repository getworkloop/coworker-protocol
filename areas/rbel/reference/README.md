# Published Bel reference

These are the files linked from [Paul Graham’s Bel page](https://www.paulgraham.com/bel.html):

- [Bel source](https://sep.turbifycdn.com/ty/cdn/paulgraham/bel.bel), saved as `paul-graham-bel.bel`.
- [Bel language guide](https://sep.turbifycdn.com/ty/cdn/paulgraham/bellanguage.txt), saved as `paul-graham-bel-guide.txt`.

Run `python3 projects/bel-source-completion/check-source.py` from the repository root to compare these copies with the RBel document. The source check preserves the text of each form and permits reordering. The guide check accounts for RBel markup and the moved section, and pins the normalized document to detect changes to its existing additions.
