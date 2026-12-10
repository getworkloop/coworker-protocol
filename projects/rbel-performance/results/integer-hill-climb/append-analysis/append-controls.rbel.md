# Prepared append controls

Inputs are prepared before timing; each case completes the operation and returns a marker.

```rbel code
(set append-control-13 '((t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t))
     append-control-14 '((t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t))
     append-control-99 '((t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t) (t t t t t t t t t t))
     append-control-512 '((t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) tail)
     append-control-513 '((t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) tail)
     append-control-99-count (parseint (rev "99") i10))
```

```rbel id=append-13 example
(do (apply append append-control-13) 'done)
=> done
```

```rbel id=append-14 example
(do (apply append append-control-14) 'done)
=> done
```

```rbel id=append-99 example
(do (apply append append-control-99) 'done)
=> done
```

```rbel id=append-512 example
(do (apply append append-control-512) 'done)
=> done
```

```rbel id=append-513 example
(do (apply append append-control-513) 'done)
=> done
```

```rbel id=map-constant-99 example
(do (map (con i10) append-control-99-count) 'done)
=> done
```

