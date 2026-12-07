# Naming files in the Bel world

The stream layer associates files with entries in the Bel world. It translates Bel filename values before accessing those entries.

```rbel code
; Each file has a header followed by its bits in reading order. A cursor
; points to the cell immediately before the next bit, including the header
; before the first bit. A new output replaces the named file. Handles already
; open on its previous contents retain their own positions and contents.
(def bw-file-entry (key create)
  (let directory '(bw-file-directory)
    (let entry (mx-assoc key (cdr directory))
      (if entry entry
          create (let fresh (join key (join nil nil))
                   (do (xdr directory (join fresh (cdr directory))) fresh))
          nil))))
(def bw-file-name (name)
  (if name (sym name) (err 'empty-file-name)))
(def bw-file-replace (key bits opening)
  ; Allocate the new contents and handle before changing the directory.
  (let header (join nil bits)
    (let result (if opening (rbel-internal-stream-wrap (join 'out header)) t)
      (let entry (bw-file-entry key t)
        (do (xdr entry header) result)))))
(def bw-stream-open (name direction)
  (if (id direction 'in)
        (let entry (bw-file-entry (bw-file-name name) nil)
          (if entry (rbel-internal-stream-wrap (join direction (cdr entry))) (err 'file-not-found)))
      (id direction 'out) (bw-file-replace (bw-file-name name) nil t)
      (err 'invalid-stream-direction)))
(def bw-initial-stream (direction)
  (let header (cdr (bw-file-entry (if (id direction 'in) \i \o) t))
    (if (car header) (car header)
      (xar header (rbel-internal-stream-wrap (join direction header))))))
(def bw-stream-cursor (handle direction)
  (let state (rbel-internal-stream-state (if handle handle (bw-initial-stream direction)))
    (if (id (car state) direction) state (err 'wrong-stream-direction))))
(def bw-stream-read (handle)
  (let state (bw-stream-cursor handle 'in)
    (let next (cdr (cdr state))
      (if next (do (xdr state next) (car next)) 'eof))))
(def bw-stream-write (bit handle)
  (if (if (id bit \0) t (id bit \1))
    (let state (bw-stream-cursor handle 'out)
      (let next (join bit nil)
        (do (xdr (cdr state) next) (xdr state next) bit)))
    (err 'invalid-bit)))
(def bw-stream-op (op args)
  (if (mx-member op '(ops wrb))
    (if (cdr (cdr args)) (err 'too-many-arguments)
      (if (id op 'ops) (bw-stream-open (car args) (mx-second args))
        (bw-stream-write (car args) (mx-second args))))
    (if (cdr args) (err 'too-many-arguments)
      (id op 'rdb) (bw-stream-read (car args))
      (let state (rbel-internal-stream-state (car args))
        (if (id op 'stat) (car state)
          (do (xar state 'closed) (xdr state nil) nil))))))

; File transport uses nil for the initial input or output. Separate character
; keys keep both distinct from every named file, including "nil".
(def bw-file-get (name)
  (let entry (bw-file-entry (if name (bw-file-name name) \o) (id name nil))
    (if entry (join t (cdr (cdr entry))) nil)))
(def bw-valid-bits (bits fast)
  (if (mx-pair bits)
    (if (if (id (car bits) \0) t (id (car bits) \1))
      (let next (if (mx-pair fast) (if (mx-pair (cdr fast)) (cdr (cdr fast)) nil) nil)
        (if (if next (id next (cdr bits)) nil) nil (bw-valid-bits (cdr bits) next)))
      nil)
    (id bits nil)))
(def bw-file-put (name bits)
  (if (bw-valid-bits bits bits)
    (bw-file-replace (if name (bw-file-name name) \i) bits nil)
    (err 'invalid-file-bits)))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(mx-pair "file")
=>
t
```
