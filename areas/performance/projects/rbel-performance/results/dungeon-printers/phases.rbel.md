# Dungeon printer phase probes

Run this document with `--benchmark` to time calls on flat strings ending in LF.
Each call returns `t` so formatting its result adds no string-length-dependent cost.

```rbel id=namedups-8 example
(do (namedups "aaaaaaa
") t)
=> t
```

```rbel id=escapes-8 example
(do (map (fn (c) (in c \" \\)) "aaaaaaa
") t)
=> t
```

```rbel id=queue-8 example
(do (let q (newq) (map (fn (c) (enq c q)) "aaaaaaa
")) t)
=> t
```

```rbel id=prstring-8 example
(do (prstring "aaaaaaa
" (newq) nil nil) t)
=> t
```

```rbel id=namedups-32 example
(do (namedups "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
") t)
=> t
```

```rbel id=escapes-32 example
(do (map (fn (c) (in c \" \\)) "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
") t)
=> t
```

```rbel id=queue-32 example
(do (let q (newq) (map (fn (c) (enq c q)) "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
")) t)
=> t
```

```rbel id=prstring-32 example
(do (prstring "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
" (newq) nil nil) t)
=> t
```

```rbel id=namedups-128 example
(do (namedups "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
") t)
=> t
```

```rbel id=escapes-128 example
(do (map (fn (c) (in c \" \\)) "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
") t)
=> t
```

```rbel id=queue-128 example
(do (let q (newq) (map (fn (c) (enq c q)) "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
")) t)
=> t
```

```rbel id=prstring-128 example
(do (prstring "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
" (newq) nil nil) t)
=> t
```

```rbel id=dungeon-prsymbol example
(do (prsymbol 'dungeon-crawler (newq)) t)
=> t
```
