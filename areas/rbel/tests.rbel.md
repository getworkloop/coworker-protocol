# Bel language tests

The Rust test harness evaluates these examples with both a plain and a library-backed evaluator. Each run starts fresh. The macro example uses the definition in the preceding code block.

```rbel example=literals
t
=> t

nil
=> nil

\a
=> \a
```

```rbel example=function-calls
(no nil)
=> t

(no 'a)
=> nil

(atom '(a))
=> nil

(atom (no nil))
=> t
```

```rbel example=anaphoric-if
(aif)
=> nil

(aif 'fallback)
=> fallback

(aif nil (err 'wrong) '(answer) (car it) (err 'wrong))
=> answer

((fn (it) (aif nil (err 'wrong) it)) 'outer)
=> outer
```

```rbel example=quasiquote
(let (x . y) '(a . b) `(,x . ,y))
=> (a . b)

(let join 'shadowed `(a ,join))
=> (a shadowed)
```

```rbel code
(mac quote-form (form) (join 'quote (join form nil)))
```

```rbel example=macro-expansion
(quote-form (err 'unexpected))
=> (err (quote unexpected))
```

```rbel example=apply
(apply (fn args args) '(a b))
=> (a b)

(apply (fn args args) 'a 'b '(c d))
=> (a b c d)

(apply (fn args args) nil)
=> nil
```

```rbel example=lazy-branches-and-capture
(let call apply (call join 'a '(b)))
=> (a . b)

(if nil (err 'unexpected) t 'selected (err 'unexpected))
=> selected

(if nil (err 'unexpected) 'fallback)
=> fallback

(let scope 'captured ((fn () scope)))
=> captured

(quote (err unexpected))
=> (err unexpected)
```

```rbel example=parameter-binding
((fn ((x . y) (o z x)) (list x y z)) '(a . b))
=> (a b a)

((fn ((x . y) (o z (err 'unexpected))) (list x y z)) '(a . b) nil)
=> (a b nil)
```
