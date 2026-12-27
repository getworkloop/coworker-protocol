# Follow a reference at one graph checkpoint

A reviewer opens a message from last week. Following its conversation
ref should show the discussion as it stood at the chosen checkpoint,
including messages newer than the original post. Reading the same
conversation today can show more.

The [CWP snapshot examples](../cwp/test-ref-snapshots.rbel.md) use
in-memory fixtures. This module resolves the same kind of reference
against the [runtime's versioned records](runtime.rbel.md#read-a-graph-at-a-checkpoint).
Require `~@/areas/cwr/refs.rbel.md` to use it.

[Run both examples](test-refs.rbel.md) with a posting session and a
reader whose access changes.

## Select a field

A relative ref pairs a CWR resource key with a list of field names.
For example, `((demo post-outcome 1) (result message_ref))` selects
a message key inside an outcome. Each selector is a symbol naming a field in a
record. Field order can change. An empty list selects the complete
value. A present field can hold nil. A missing field raises an error.
Selecting a key leaves the next read to the caller.

```rbel code
(namespace cwr)
(require "~cwr")

(define-function select--fields (data fields)
  (if fields
      (let entry (and (record? data) (get (first fields) data))
        (if entry (select--fields (second entry) (rest fields))
            (error 'field-unavailable)))
      data))
```

## Resolve a relative ref

The session identifies the graph. Resource keys are local to that graph.
Use the same session for each hop. Supply a checkpoint or `latest` and
the grants to use for this read. CWR checks the session's read grant
and the current audience first. A historical read also checks the
audience at the requested checkpoint. Callers sharing data with others
must check the audience of their answer separately.

The receipt keeps the resource key, selectors, graph checkpoint and
resource version alongside the selected data. Use its `checkpoint_ref`
for the next hop. The resource's `version_ref` can be older. This
interface leaves URL parsing and cross-graph resolution open.

```rbel code
(define-function resolve--ref (session at ref grants)
  (unless (and (list? ref) (= 2 (length ref)) (first ref)
               (list? (second ref)) (all? (second ref) symbol?)
               (or (identical? at 'latest) (integer? at)))
    (error 'invalid-ref))
  (let (key fields) ref
    (let current (cwr/read--resource-version session key 'latest grants)
      (let receipt (if (or (identical? at 'latest)
                           (= at (record/get current 'checkpoint_ref)))
                       current
                       (cwr/read--resource-version session key at grants))
        (record/with receipt 'resource_ref key 'fields fields
                     'data (select--fields (record/get receipt 'data) fields))))))
(export resolve--ref)
```
