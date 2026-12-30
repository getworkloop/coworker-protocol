# Desktop queries

Run `./build.sh` here to build the pinned i2 compiler with the RBEL
backend. Run `python3 generate.py` to update the marked sections in chat
and cwr, or add `--check` to detect drift. Commit both generated sections
so the host needs no compiler at runtime.

The backend accepts the single typed projection in src. The connection
supplies the authenticated member and the store resolves the authorized
source. Desktop sends a receipt and thread number. The response carries a
status and a JSON record string on success. Unsupported clients continue to
use history. Run `deno run -A test_thread_source.ts` from teamworkloop.

The same compiler also lowers the page selection in page/src. Generate
and check all operations together. See [Active conversation v1](live-queries.md)
for one-shot history and the opt-in live prototype.

For a fresh Desktop reset the background reader runs the parameterless
selection in sidebar/src. The host supplies the authenticated member and the
reader supplies its capabilities. On a cold read the generated plan asks the
pinned reader for a versioned join. The planner scans newest-first rows
once for conversation and message keys in this graph. The join selects
the first version at or below the checkpoint before testing membership.
It discards the index after this call. The native projection supports only
these two record kinds with plain reader lists. Changes to CWR visibility
or history cutoffs must also be checked against this path.

RBEL still authorizes the session, resolves announcements, checks source
ownership, renders timestamps and constructs the response. If the planner
is disabled, the capability is absent or the join declines, the query runs
the original sequence of 32-entry CWR batches. A successful empty join
is distinct from a declined join.

Parent, source and announcement reads omit unavailable data. Required
message reads still fail on denied access. Only projected fields leave the
reader. The host checks the position again before publishing. Serial fallback and
attention reads retain their standalone operations.
