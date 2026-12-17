```rbel code runtime
((rbel-closure (box old-cdr old-id old-car raw-xdr branch-name cdr-name)
  ((rbel-closure (installed expanded restored altered answer) answer)
   (rbel-bind cdr-name
    (rbel-closure (object)
     (rbel-branch (old-id (old-cdr object) branch-name)
       ((rbel-closure (ignored) branch-name) (raw-xdr box object))
       (old-cdr object))))
   (bootstrap-expand-if nil nil nil)
   (rbel-bind cdr-name old-cdr)
   (rbel-branch (old-cdr box)
     (raw-xdr (old-cdr box) (old-cdr (lit . e15-escaped-branch)))
     (err (old-cdr (lit . missing-captured-syntax))))
   (rbel-branch (proper nil)
      (err (old-cdr (lit . e15-skipped-mutated-if)))
      (err (old-cdr (lit . e15-unexpected-return))))))
 (join nil nil) cdr id car xdr (cdr (lit . rbel-branch)) (cdr (lit . cdr)))
```
