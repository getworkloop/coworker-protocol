# Nonzero comparator-only controls from validated live capture

```rbel code
(set probe/nz-version (lit num (+ (t t t t t) (t)) (+ nil (t)))
     probe/nz-checkpoint (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
     probe/nz-latest probe/nz-checkpoint
     probe/nz-zero (lit num (+ nil (t)) (+ nil (t))))
(if (and (id probe/nz-checkpoint probe/nz-latest)
         (< probe/nz-zero probe/nz-version)
         (< probe/nz-version probe/nz-checkpoint))
    t (err 'invalid-captured-comparison-values))
```

```rbel id=captured-nonzero-version-lte-checkpoint-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (<= probe/nz-version probe/nz-checkpoint)))
=> t
```

```rbel id=captured-zero-lte-nonzero-checkpoint-lte-latest-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (<= probe/nz-zero probe/nz-checkpoint probe/nz-latest)))
=> t
```

