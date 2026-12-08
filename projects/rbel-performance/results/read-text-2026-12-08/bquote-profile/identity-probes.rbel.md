# Public backquote identity probes

These observations use the unmodified PR #115 runtime. A safe optimization must preserve them, but they do not exhaust the semantics.

```rbel id=unchanged-subtree-sharing example
(let form (list 'bquote (list 'fixed)) (id (bel form) (bel form)))
=> t
```

```rbel id=dynamic-spine-fresh example
(let form '(bquote ((comma (quote value)))) (no (id (bel form) (bel form))))
=> t
```

A result with no commas aliases the source subtree; mutating the template changes both the earlier result and the next evaluation.

```rbel id=live-source-mutation example
(let template (list 'before)
  (let form (list 'bquote template)
    (let first (bel form)
      (do (xar template 'after) (list first (bel form))))))
=> ((after) (after))
```

```rbel id=once-only-unquote example
(let n (list nil)
  (let form (list 'bquote (list (list 'comma (list 'xdr (list 'quote n) (list 'quote (list 'called))))))
    (do (bel form) (cdr n))))
=> (called)
```
