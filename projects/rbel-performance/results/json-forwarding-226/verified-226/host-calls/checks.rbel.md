# Calls from loaded bootstrap code

The original prepared closure calls the host primitive once with a
ready argument list. These controls use the loaded search and mapping
functions, which call their arguments through the same host-call form.
Time the traversal and its actual callbacks. Keep closures and input
construction outside the measured interval.

```rbel id=repeat-host-find example timing=closure calls=1000
((rbel-closure (f xs) (rbel/compiled-find f xs))
 car (quote ((nil) (nil) (nil) (found))))
=> (found)
```

```rbel id=repeat-host-map example timing=closure calls=1000
((rbel-closure (f lists) (rbel/map-onto f lists nil))
 car (quote (((a) (b) (c) (d) (e) (f) (g) (h)))))
=> (a b c d e f g h)
```
