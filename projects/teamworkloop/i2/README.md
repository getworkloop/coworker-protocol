# Thread source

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
and check both operations together. See [Active conversation v1](live-queries.md)
for one-shot history and the opt-in live prototype.
