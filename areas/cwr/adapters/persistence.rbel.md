# Reopen a local CWR graph

The project supplies its declarations, executable bindings and initial
resources on each start. Only the latest committed records and retry
receipts cross the process boundary. Reloading them runs no handlers.

## Data values

Local conversation records contain proper lists, symbols, strings and
integers. Preserve symbol identity separately from text, even when a message
looks like code. Loading a record only decodes data.

```rbel code=values
(namespace nil)
(def persistent/encode (value)
  (if (no value) 'null
      (symbol value) (list 'object (list "symbol" (nom value)))
      (int value) (std/json/writer/integer value)
      (string value) value
      (cons 'array (map value persistent/encode))))

(def persistent/decode (value)
  (if (id value 'null) nil
      (id (car value) 'object) (sym (record/get (cdr value) "symbol"))
      (id (car value) 'array) (map (cdr value) persistent/decode)
      (id (car value) 'number) (rbel/integer/from-text (cadr value))
      value))

(def persistent/data (tag row)
  (rbel/json (list 'encode (list 'array tag (persistent/encode row)))))
```

## Reopen

Save the last written checkpoint and the tail of the request list next
to the graph state cell. CWR prepends new requests even when the checkpoint
is unchanged. The host returns an empty array for a new graph.

```rbel code=restore
(def persistent/install (graph payload)
  (unless (id (car payload) 'array) (err 'invalid-stored-graph))
  (let cell (cadr graph)
    (if (no (cdr payload))
        (xdr cell (list 0 nil))
        (withs (latest (rbel/integer/from-text (cadr payload))
                base (keep (fn (row) (= (cadr row) 0)) (cadr (car cell)))
                records nil requests nil)
          (map (cddr payload)
            (fn (text)
              (let (type tag data) (rbel/json (list 'decode text))
                (unless (id type 'array) (err 'invalid-stored-record))
                (if (= tag "resource") (push (persistent/decode data) records)
                    (= tag "request") (push (persistent/decode data) requests)
                    (err 'invalid-stored-record)))))
          (xar cell (list latest (append records base) requests))
          (xdr cell (list latest requests)))))
  t)

(def persistent/restore (graph)
  (persistent/install graph (rbel/capability "cwr.load" 'null)))
```

## Save

Rows arrive newest first. For a resource modified several times, commit
only its last value. The host also indexes message placement and reply
links, using the checkpoint for ordering.

```rbel code=save
(def persistent/resource (row)
  (withs ((ref version readers data) row
          kind (if (pair ref) (nom (cadr ref)) "resource")
          message (= kind "message")
          reply (and message (record/get data 'reply_to_message_ref)))
    (list 'array kind (prs ref)
          (if message (prs (record/get data 'conversation_ref)) "")
          (if reply (prs reply) "")
          (persistent/data "resource" row)
          (rbel/integer/to-text version))))

(def persistent/changes (graph)
  (let (latest records requests) (cwr/get--graph-state graph)
    (let (previous tail) (cdr (cadr graph))
      (with (rows nil seen nil)
        (while (and records (< previous (cadr (car records))))
          (let row (pop records)
            (unless (mem (car row) seen)
              (push (car row) seen)
              (push (persistent/resource row) rows))))
        (while (no (id requests tail))
          (unless requests (err 'missing-request-history))
          (let row (pop requests)
            (push (list 'array "request" (prs (car row)) "" ""
                        (persistent/data "request" row)
                        (rbel/integer/to-text latest)) rows)))
        (cons 'array (cons (rbel/integer/to-text latest) rows))))))

(def persistent/save (graph)
  (let changes (persistent/changes graph)
    (when (cddr changes)
      (unless (id t (rbel/capability "cwr.save" changes)) (err 'save-failed))
      (let (latest rows requests) (cwr/get--graph-state graph)
        (xdr (cadr graph) (list latest requests)))))
  t)
```
