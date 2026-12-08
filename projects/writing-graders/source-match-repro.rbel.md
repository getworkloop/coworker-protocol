# Ordered source match reproduction

This isolates the exact prefix and source-scanning functions used by the
unmerged RBel assessment migration. The benchmark supplies a synthetic document
so it does not require model calls or review data. The Python benchmark checks
offsets for a match at the start and after 1,000 characters and reports elapsed
time without imposing a machine-dependent performance threshold. The timing
includes document loading, JSON input conversion and Wasm execution.

On 2026-12-08, a local run with a Wasm build from commit `765780a7`
returned offsets 0 and 1,000 in 0.039 and 7.911 seconds respectively.
These are single observations, not a portable performance requirement.

From the repository root:

```sh
RBEL_WASM=/tmp/rbel-source-match.wasm sh areas/rbel/python-integration/build-wasm.sh
python3 -m venv /tmp/rbel-match-venv
/tmp/rbel-match-venv/bin/pip install -r areas/rbel/python-integration/requirements.txt
RBEL_WASM=/tmp/rbel-source-match.wasm /tmp/rbel-match-venv/bin/python projects/writing-graders/benchmark_source_match.py
```


```rbel code=source-match-repro
(def voice/prefix (needle haystack)
  (if (no needle) t
      (no haystack) nil
      (id (car needle) (car haystack))
      (voice/prefix (cdr needle) (cdr haystack))
      nil))

(def voice/find-clause (needle remaining offset)
  (if (voice/prefix needle remaining)
      offset
      (no remaining) (err 'clause-not-in-source)
      (voice/find-clause needle (cdr remaining) (+ offset 1))))
```
