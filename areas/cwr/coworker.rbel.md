# The CWR coworker

The `cwr` coworker provides actions for reading shared conversation history
and recovering the current request. A pack can include it explicitly and
supply the grants for its software integration. Each read uses the requesting
coworker's session, grants, and source checkpoint, so access to a conversation
does not give access to other coworkers' private work.

```rbel code=cwr-coworker-runtime
(load "runtime.rbel.md")
```

## Read shared records

`cwr/resource/read-data` returns the data visible to a session at a checkpoint.
`cwr/working-record` pairs that data with its reference, so a recipient can
identify the original record.

```rbel code=cwr-working-read
(def cwr/resource/read-data (session ref at grants)
  (std/field (cwr/read-resource session ref at grants) 'data))

(def cwr/working-record (session ref at grants)
  (list (list 'ref ref) (list 'data (cwr/resource/read-data session ref at grants))))
```

## Encode records

A record is delivered as JSON. When encoding an action's `input`, preserve
symbols, characters, lists, and pairs with explicit type tags; ordinary record
fields use their JSON representation. `cwr/working-record-text` encodes the
result as text for delivery or chunking.

```rbel code=cwr-record-json
(def cwr/working-json (value (o typed))
  (if (no value) 'null
      (symbol value) (if typed (list 'array "symbol" (nom value)) (nom value))
      (char value) (if typed (list 'array "character" (list value)) (list value))
      (and (pair value) (char (car value)) (or (no typed) (string value))) value
      (and (pair value) (id 'lit (car value)) (int value)) value
      (and (cwr/assembly-record-p value) (all (fn (entry) (symbol (car entry))) value))
        (cons 'object (map (fn ((key field))
          (list (nom key) (cwr/working-json field (or typed (id key 'input))))) value))
      (proper value)
        (append (if typed '(array "list") '(array))
          (map (fn (item) (cwr/working-json item typed)) value))
      (and typed (pair value))
        (list 'array "pair" (cwr/working-json (car value) t) (cwr/working-json (cdr value) t))
      (prs value)))

(def cwr/working-record-text (record)
  (json/encode (cwr/working-json record)))
```

A typed symbol retains its type and spelling. Without typed encoding, it is a
JSON string.

```rbel example=cwr-working-json
(cwr/working-json 'ready t)
=> (array "symbol" "ready")

(cwr/working-json 'ready)
=> "ready"
```

## Select recent records

`cwr/read-recent-records` reads the newest requested references at the checkpoint.
It returns the records without selecting a provider's encoding or size limit.
`cwr/text/fits-in-blocks-p` checks whether text fits in blocks of 100 characters.

```rbel code=cwr-recent-records
(def cwr/text/fits-in-blocks-p (text blocks)
  (while (and text (> blocks 0))
    (set text (drop 100 text))
    (set blocks (- blocks 1)))
  (no text))

(def cwr/read-recent-records (session refs count at grants)
  (map (fn (ref) (cwr/working-record session ref at grants))
       (rev (first count (rev refs)))))
```

A short record fits one block, but not a zero-block allowance.

```rbel example=cwr-working-text-within
(cwr/text/fits-in-blocks-p "hello" 1)
=> t

(cwr/text/fits-in-blocks-p "hello" 0)
=> nil
```

## Capture the source checkpoint

A response sees shared messages and progress as they stood when its source
message arrived. Read the response invocation and its original request at
admission. The source must be the last message at that checkpoint. The
snapshot contains the checkpoint, earlier message references, progress
references, and the current invocation, request, and source records.

```rbel code=cwr-source-snapshot
(def cwr/working-snapshot (session parent source conversation grants)
  (withs (at (caddr source)
          current (cwr/working-record session source at grants)
          thread (cwr/resource/read-data session conversation at grants)
          messages (std/field thread 'message_refs)
          response (cwr/resource/read-data session parent (caddr parent) grants)
          request (cwr/working-record session (std/field response 'request_ref)
                    (caddr parent) grants))
    (if (no (= source (last messages))) (err 'source-message-not-in-conversation))
    (list at (rev (cdr (rev messages))) (std/field thread 'progress_outcome_refs)
          (list (list (list 'invocation_ref parent) (list 'invocation response)
                      (list 'input request))
                current))))
```

## Browse the snapshot

A browse call reads one earlier message or progress record by its one-based
index. An offset selects a 300-character chunk of the encoded record, starting
at zero. The response provides the text, a next offset when more is available,
and a flag if the maximum offset is reached. Recovering the current request
uses the same chunk format. Each call checks the requesting session's read grant.

```rbel code=cwr-browse-records
(def cwr/working-chunk (value offset)
  (if (no (and (int offset) (<= 0 offset 1000)))
      (err 'invalid-working-context-offset))
  (let remaining (cwr/working-record-text value)
    (repeat offset
      (if (no remaining) (err 'invalid-working-context-offset))
      (set remaining (drop 300 remaining)))
    (json/encode
      (list 'object (list "text" (first 300 remaining))
                    (list "next_offset" (if (and (< offset 1000) (drop 300 remaining))
                                            (+ offset 1) 'null))
                    (list "limit_reached" (if (and (= offset 1000) (drop 300 remaining))
                                              t 'false))))))

(def cwr/working-browse (session snapshot name arguments grants)
  (let (at refs updates request) snapshot
    (withs (input arguments
            offset (or (std/field input 'offset) 0)
            index (std/field input 'index)
            records (if (= name "cwr.browse_progress") updates refs))
      (cwr/demo-authorize session 'read-resource grants)
      (if (= name "cwr.read_current_request")
          (cwr/working-chunk request offset)
          (if (and (int index) (<= 1 index (len records)))
              (cwr/working-chunk
                (cwr/working-record session (nth index records) at grants) offset)
              (err 'shared-message-index-unavailable))))))
```

## Define context actions

Each action requires `read-resource`, names its input fields, and returns text.
The runtime supplies the parent response reference in the action input. The
namespace description and action descriptions travel with these declarations
when an integration exposes the actions as tools.

```rbel code=cwr-context-contract
(set cwr/tool-namespace-description "Coworker Runtime operations")

(def cwr/context-contract (description fields)
  (list '(capability read-resource)
        (list 'description description)
        (list 'input fields)
        (list 'input_valid (fn (input) (std/field input 'parent)))
        (list 'output_valid (fn (input output) (string (std/field output 'text))))))
```

The two browse actions take an index and optional offset. Recovering the
current request takes only the optional offset.

```rbel code=cwr-context-actions
(set cwr/context-actions
  (list
    (list 'browse_conversation
      (cwr/context-contract
        "Read one earlier shared message by its index, starting at 1 for the oldest. Optional chunk offset starts at 0."
        '((index (integer) (required) (minimum 1)) (offset (integer) (minimum 0)))))
    (list 'browse_progress
      (cwr/context-contract
        "Read one earlier shared progress record by its index, starting at 1 for the oldest. Optional chunk offset starts at 0."
        '((index (integer) (required) (minimum 1)) (offset (integer) (minimum 0)))))
    (list 'read_current_request
      (cwr/context-contract
        "Recover the current invocation and full source after compaction. Optional chunk offset starts at 0."
        '((offset (integer) (minimum 0)))))))
```

## Handle a context action

The handler verifies that the action belongs to the pending response and that
the caller is its executor. It opens the caller's integration session, then
reads the snapshot under the grants recorded on the action. This preserves
the caller's access checks when `cwr` executes the request.

```rbel code=cwr-context-handler
(def cwr/context-handler (session invocation input)
  (let (actor graph) (cwr/demo-session session)
    (withs (latest (car (cwr/demo-state graph))
            child (cadr (cddr (cwr/demo-read graph actor invocation latest)))
            caller (std/field child 'caller_ref)
            parent-ref (std/field input 'parent)
            parent (cadr (cddr (cwr/demo-read graph caller parent-ref latest)))
            integration (std/field parent 'execution_integration_ref)
            caller-session (cwr/open-session (std/field (car graph) 'runtime_ref)
                              graph caller integration)
            grants (std/field child 'requested_grant_refs))
      (if (no (and (= parent-ref (std/field child 'parent_invocation_ref))
                   (id caller (std/field parent 'executor_ref))
                   (id 'pending (std/field parent 'state))))
          (err 'invalid-context-parent))
      (let snapshot (cwr/working-snapshot caller-session parent-ref
                       (std/field parent 'source_message_ref)
                       (std/field parent 'conversation_ref) grants)
        (list (list 'text
          (cwr/working-browse caller-session snapshot
            (append "cwr." (nom (std/field child 'action)))
            input grants)))))))
```

## Declare the coworker

The `cwr` coworker binds its context actions to the software handler. A pack
can include this declaration and install the `software` action adapter. The
[working-context fixture](../../projects/cwr-working-context/codex/fixture.rbel.md)
shows the coworker, adapter, and grants assembled into a graph; the
[context check](../../projects/cwr-working-context/codex/context-check.rbel.md)
exercises browsing and denied access.

```rbel code=cwr-coworker
(set cwr/coworker
  (cwp/define-coworker
    (list '(ref cwr)
          (list 'actions cwr/context-actions)
          '(integrations ((cwr-software software action)))
          '(default_integration cwr-software)
          (list 'action_bindings
            (map (fn ((name contract)) (list 'cwr-software name cwr/context-handler))
                 cwr/context-actions)))))
```

## Invoke a context action

The caller's session requests the action and reads its recorded outcome. CWR
links it to the response and runs it under the coworker's execution grants.
The caller supplies decoded action input; provider adapters choose how to
represent the resulting outcome.

```rbel code=cwr-invoke-context-action
(def cwr/context-tool-actions (session)
  (let (actor graph) (cwr/demo-session session)
    (keep (fn ((name contract)) contract)
      (map (fn ((name contract)) (list name (cwr/action-contract graph 'cwr name)))
           cwr/context-actions))))

(def cwr/context-tool-action (name)
  (let entry (find (fn ((action contract)) (= name (append "cwr." (nom action))))
                   cwr/context-actions)
    (if entry (car entry))))

(def cwr/invoke-context-action (session parent action call-id input read-grants)
  (let (actor graph) (cwr/demo-session session)
    (withs (integration (std/field (std/field (car graph) 'bindings) 'cwr)
            grants (std/field (std/field (car graph) 'execution_grants) (list 'cwr integration))
            child (cwr/demo-link-delegated-invocation session parent
              (cwr/request-invocation session 'cwr action
                (list (list 'request_id (prs (list parent call-id)))
                      (list 'parent_invocation_ref parent)
                      (list 'input (cons (list 'parent parent) input))) read-grants))
            executor (cwr/open-session (std/field (car graph) 'runtime_ref) graph 'cwr integration)
            outcome-ref (cwr/run-invocation executor child grants))
      (cwr/resource/read-data session outcome-ref 'latest read-grants))))
```
