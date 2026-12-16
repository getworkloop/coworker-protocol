# CWR stage tracing

The host can enable stage messages while diagnosing a CWR workflow. Each
message is written to stderr with a `CWR_TRACE` prefix. Tracing is disabled by
default; the host may set `cwr/trace-enabled` when it opens a worker.
`cwr/trace--event` also serves as the callback for adapters that report stages.

```rbel code=trace
(namespace cwr)
(if (not (get 'cwr/trace-enabled globe identical?))
    (set cwr/trace-enabled nil))

(define-function trace--event (name)
  (if cwr/trace-enabled
      (rbel/write-text (append "CWR_TRACE " name (list \lf)) rbel/stderr)))
(export trace--event)
```
