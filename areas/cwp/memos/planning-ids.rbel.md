# Planning publication IDs

The pack keeps the UUIDv7s issued for its two publications here. Each
row stores a logical ID and the revision IDs for task definitions 11
and 21. A new publication reuses the logical ID that CWP recorded on
the previous definition. Reordering the declarations leaves each
allocation unchanged. The graph log persists the published pins.

```rbel code
(namespace planning-ids)
```

```rbel code bind=issued
'((project ((logical "01a2c803-fda7-7a76-af02-5d02eeec47a6")
             (initial "01a2c803-fda7-712e-a906-ac5a2a6beb96")
             (expanded "01a2c803-fda7-7e1e-ab54-6b4339bea153")))
  (manager ((logical "01a2c803-fda7-754d-a4fa-30f4f12b88e2")
             (initial "01a2c803-fda7-7c8d-bc71-9f9fb0f25757")
             (expanded "01a2c803-fda7-7a97-a71b-8d1e18738760")))
  (assignee ((logical "01a2c803-fda7-7865-89c8-145dfdabf2a1")
             (initial "01a2c803-fda7-770d-bb08-969b398ff49c")
             (expanded "01a2c803-fda7-7e34-85ca-9096990e5d34")))
  (reviewer ((logical "01a2c803-fda7-75f4-9f7b-6b0a2a878ff1")
             (initial "01a2c803-fda7-7b91-98fe-1e0fb25c1155")
             (expanded "01a2c803-fda7-739e-b406-98ed4c28f1cd"))))
```

Reject requests outside this pack’s allocation.

```rbel code
(define-function allocator (edition)
  (function (owner name purpose)
    (unless (= owner 'cwp://01940000-0000-7000-8000-000000000001)
      (error 'unknown-type))
    (or (record/get (record/get issued name)
          (if (= purpose 'logical) 'logical edition))
        (error 'unknown-allocation))))
(export allocator)
```
