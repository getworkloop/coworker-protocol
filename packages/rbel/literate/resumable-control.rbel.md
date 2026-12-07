# Direct continuations and threads

These examples run in order, each in a separate call to the same Wasm
instance. The global bindings retain the continuations between calls.

```rbel code
(def list xs xs)
(set events nil color 'global)
(def mark (value) (do (set events (join value events)) value))
(def wait-for (cell turns)
  (if (car cell) (car cell)
      turns (wait-for cell (cdr turns))
      'starved))
(mac capture-expansion ()
  (ccc (fn (continuation) (set expand-again continuation) ''first)))
```

### Capture in an argument

```rbel example=resumable-control
(list (mark 'prefix)
      (ccc (fn (continuation) (set resume continuation) 'first))
      (mark 'suffix))
=>
(prefix first suffix)
```

### First resume

```rbel example=resumable-control
(resume 'second)
=>
(prefix second suffix)
```

### Second resume

```rbel example=resumable-control
(apply resume '(third))
=>
(prefix third suffix)
```

### Completed operands stay completed

```rbel example=resumable-control
events
=>
(suffix suffix suffix prefix)
```

### Capture inside a dynamic binding

```rbel example=resumable-control
(dyn color 'captured
  (list (ccc (fn (continuation) (set resume-dyn continuation) 'one)) color))
=>
(one captured)
```

### Unwind invoker before restoring captured binding

```rbel example=resumable-control
(dyn color 'invoker
  (after (resume-dyn 'two) (mark color)))
=>
(two captured)
```

### Cleanup observed invoking binding

```rbel example=resumable-control
(list (car events) color)
=>
(invoker global)
```

### Jump within a shared protection

```rbel example=resumable-control
(do (set cleanups nil)
    (after (let answer (ccc (fn (continuation) (set revisit continuation) 'enter))
             (if (id answer 'enter) (revisit 'later) answer))
           (set cleanups (join 'out cleanups))))
=>
later
```

### Shared protection exited once

```rbel example=resumable-control
cleanups
=>
(out)
```

### Reenter protection

```rbel example=resumable-control
(revisit 'last)
=>
last
```

### Reentered protection cleaned up

```rbel example=resumable-control
cleanups
=>
(out out)
```

### Capture in optional default

```rbel example=resumable-control
((fn ((o arg (ccc (fn (k) (set default-again k) 'first)))) (list 'default arg)))
=>
(default first)
```

### Resume optional default

```rbel example=resumable-control
(default-again 'second)
=>
(default second)
```

### Capture operator

```rbel example=resumable-control
((ccc (fn (k) (set operator-again k) (fn (arg) (list 'first arg)))) 'operand)
=>
(first operand)
```

### Resume operator

```rbel example=resumable-control
(operator-again (fn (arg) (list 'second arg)))
=>
(second operand)
```

### Capture in expander

```rbel example=resumable-control
(list 'expanded (capture-expansion))
=>
(expanded first)
```

### Resume expander

```rbel example=resumable-control
(expand-again ''second)
=>
(expanded second)
```

### Ccc supplies continuation literal to an ordinary macro call

```rbel example=resumable-control
(ccc (lit mac (lit clo nil (form) (join 'quote (join (car form) nil)))))
=>
lit
```

### Capture in place

```rbel example=resumable-control
(do (set left-cell (join 'left nil) right-cell (join 'right nil))
    (set (car (ccc (fn (k) (set place-again k) left-cell))) 'updated))
=>
updated
```

### Resume place

```rbel example=resumable-control
(place-again right-cell)
=>
updated
```

### Both assignments visible

```rbel example=resumable-control
(list (car left-cell) (car right-cell))
=>
(updated updated)
```

### Capture under catch

```rbel example=resumable-control
(try (car (ccc (fn (k) (set under-catch k) '(ok))))
     (catch problem (list 'caught problem)))
=>
ok
```

### Restore catch

```rbel example=resumable-control
(under-catch 'atom)
=>
(caught type-error)
```

### Error handler supplies missing operand

```rbel example=resumable-control
(dyn err (fn (problem) 'fixed)
  (join (car 'bad) 'tail))
=>
(fixed . tail)
```

### Handler resumes an unbound argument

```rbel example=resumable-control
(dyn err (fn (problem) 'fixed)
  (join missing-operand 'tail))
=>
(fixed . tail)
```

### Handler resumes between computed operands

```rbel example=resumable-control
(dyn err (fn (problem) 'fixed)
  (list (car '(first)) missing-middle (car '(last))))
=>
(first fixed last)
```

### Inner catch handles the error first

```rbel example=resumable-control
(dyn err (fn (problem) 'outer)
  (join (try (car 'bad) (catch problem 'inner)) 'tail))
=>
(inner . tail)
```

### Thread shares lexical and global cells

```rbel example=resumable-control
(do (let lexical 'shared
      (dyn color 'private
        (thread (do (set child-view (list lexical color)) 'done))))
    'done)
=>
done
```

### Child has independent dynamic scope

```rbel example=resumable-control
child-view
=>
(shared global)
```

### Thread started under lock

```rbel example=resumable-control
(do (set child-ran nil)
    (dyn lock t
      (do (thread (do (set child-ran t) 'done))
          (set observed-under-lock child-ran)))
    'done)
=>
done
```

### Child runs after lock is released

```rbel example=resumable-control
(list observed-under-lock child-ran)
=>
(nil t)
```

### Both runnable threads advance

```rbel example=resumable-control
(do (set gate (join) reply (join) turns '(a b c d e f g h i j k l m n o p))
    (thread (do (xar reply (wait-for gate turns)) 'done))
    (xar gate 'ready)
    (set parent-observed (wait-for reply turns))
    'done)
=>
done
```

### Handshake completed before parent finished

```rbel example=resumable-control
(list parent-observed (car reply))
=>
(ready ready)
```

### Last thread provides the final value

```rbel example=resumable-control
(thread 'last-child)
=>
last-child
```

### Thread expression gives parent nil

```rbel example=resumable-control
(join (thread 'child) 'parent)
=>
(nil . parent)
```

### Nested thread drains the queue

```rbel example=resumable-control
(thread (thread 'grandchild))
=>
grandchild
```

### Child resumes a continuation while another thread is queued

```rbel example=resumable-control
(do (set other-ran nil from-child nil)
    (let label (ccc (fn (k) (set cross-k k) 'entry))
      (if (id label 'entry)
          (dyn lock t
            (do (thread (do (set other-ran t) 'done))
                (thread (cross-k 'resumed))
                'done))
          (set from-child label)))
    'done)
=>
done
```

### Jump retains live scheduler queue

```rbel example=resumable-control
(list other-ran from-child)
=>
(t resumed)
```
