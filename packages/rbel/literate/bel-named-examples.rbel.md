# Named Bel examples

These named assertions and pending prompts correspond to the executable
definitions in `bel.rbel.md`. They are a corpus for a future native example
checker; the `rbel` command does not currently run them.

```rbel example=nested-addition
(+ 8 5)
=> 13
```

```rbel example=quote-01
(quote a)
=> a
```

```rbel example=quoted-01
'a
=> a
```

```RBel pending=transcript-a-01
> a
10
```

```rbel example=quoted-02
'a
=> a
```

```rbel example=id-01
(id 'a 'a)
=> t
```

```rbel example=id-02
(id 'a 'b)
=> nil
```

```rbel example=id-03
(id '(a b) '(a b))
=> nil
```

```rbel example=join-01
(join 'a 'b)
=> (a . b)
```

```rbel example=join-02
(join 'a)
=> (a)
```

```rbel example=id-04
(id (join 'a 'b) (join 'a 'b))
=> nil
```

```rbel example=car-01
(car '(a . b))
=> a
```

```rbel example=car-02
(car '(a b))
=> a
```

```rbel example=car-03
(car nil)
=> nil
```

```rbel example=cdr-01
(cdr '(a . b))
=> b
```

```rbel example=cdr-02
(cdr '(a b))
=> (b)
```

```rbel example=type-01
(type 'a)
=> symbol
```

```rbel example=type-02
(type '(a))
=> pair
```

```rbel example=type-03
(type \a)
=> char
```

```RBel pending=transcript-x-01
> x
(a . b)
> (xar x 'c)
c
> x
(c . b)
```

```RBel pending=transcript-x-02
> x
(c . b)
> (xdr x 'd)
d
> x
(c . d)
```

```rbel example=sym-01
(sym "foo")
=> foo
```

```rbel example=nom-01
(nom 'foo)
=> "foo"
```

```rbel example=quote-02
(quote a)
=> a
```

```rbel example=lit-01
(lit a)
=> (lit a)
```

```rbel example=primitive-value
car
=> (lit prim car)
```

```rbel example=join-03
(join 'a 'b)
=> (a . b)
```

```rbel example=apply-01
(apply join '(a b))
=> (a . b)
```

```rbel example=apply-02
(apply join 'a '(b))
=> (a . b)
```

```RBel pending=transcript-where-01
> (where (cdr x))
((a b c) d)
```

```RBel pending=transcript-x-03
> x
a
> (dyn x 'z (join x 'b))
(z . b)
> x
a
```

```rbel example=set-x
(set x 'a)
=> a
```

```rbel example=quasiquote-x
(set x 'a)
`(x ,x y)
=> (x a y)
```

```rbel example=quasiquote-x-sum
(set x 'a)
`(x ,x y ,(+ 1 2))
=> (x a y 3)
```

```rbel example=set-y
(set y '(c d))
=> (c d)
```

```rbel example=quasiquote-splice-y
(set y '(c d))
`(a b ,@y e f)
=> (a b c d e f)
```

```rbel example=no-01
(no nil)
=> t
```

```rbel example=no-02
(no 'a)
=> nil
```

```rbel example=atom-01
(atom \a)
=> t
```

```rbel example=atom-02
(atom nil)
=> t
```

```rbel example=atom-03
(atom 'a)
=> t
```

```rbel example=atom-04
(atom '(a))
=> nil
```

```rbel example=all-01
(all atom '(a b))
=> t
```

```rbel example=all-02
(all atom nil)
=> t
```

```rbel example=all-03
(all atom '(a (b c) d))
=> nil
```

```rbel example=some-01
(some atom '((a b) (c d)))
=> nil
```

```rbel example=some-02
(some atom '((a b) c (d e)))
=> (c (d e))
```

```RBel pending=all-pending-01
(all atom 'a)
>
```

```rbel example=reduce-01
(reduce join '(a b c))
=> (a b . c)
```

```rbel example=cons-01
(cons 'a '(b c))
=> (a b c)
```

```rbel example=join-04
(join 'a '(b c))
=> (a b c)
```

```rbel example=cons-02
(cons 'a 'b 'c '(d e f))
=> (a b c d e f)
```

```rbel example=append-01
(append '(a b c) '(d e f))
=> (a b c d e f)
```

```rbel example=append-02
(append '(a) nil '(b c) '(d e f))
=> (a b c d e f)
```

```rbel example=snoc-01
(snoc '(a b c) 'd 'e)
=> (a b c d e)
```

```rbel example=list-01
(list)
=> nil
```

```rbel example=list-02
(list 'a)
=> (a)
```

```rbel example=list-03
(list 'a 'b) 
=> (a b)
```

```rbel example=map-01
(map car '((a b) (c d) (e f)))
=> (a c e)
```

```rbel example=map-02
(map cons '(a b c) '(1 2 3))
=> ((a . 1) (b . 2) (c . 3))
```

```rbel example=map-03
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```

```RBel pending=transcript-nilwith-01
> (nilwith 'a)
(nil . a)
```

```RBel pending=transcript-fn-01
> ((fn- (x y) (cons x y)) 'a 'b)
(a . b)
```

```rbel example=lit-02
((lit clo ((x . a)) (y) (cons x y)) 'b)
=> (a . b)
```

```RBel pending=transcript-foo-01
> (foo 'a)
((x . a))
> (foo 'b)
((x . b))
```

```rbel example=list-04
((list 'lit 'clo nil '(x) '(+ x 1)) 2)
=> 3
```

```RBel pending=transcript-bar-01
> (bar 3)
5
```

```RBel pending=transcript-block-01
> (block 'e1 'e2 'e3)
((fn x ((fn x e3) e2)) e1)
```

```rbel example=let-01
(let x 'a 
    (cons x 'b))
=> (a . b)
```

```rbel example=let-02
(let (x . y) '(a b c) 
    (list x y))
=> (a (b c))
```

```rbel example=macro-sets-x
((macro (v) `(set ,v 'a)) x)
=> a
```

```rbel example=macro-reads-x
((macro (v) `(set ,v 'a)) x)
x
=> a
```

```rbel example=or-01
(or 'a (prn 'hello))
=> a
```

```rbel example=apply-03
(apply or '(nil nil))
=> nil
```

```rbel example=apply-04
(apply or '(nil a b))
=> a
```

```rbel example=id-05
(id '(a b) '(a b))
=> nil
```

```rbel example=structural-equality
(= '(a b) '(a b))
=> t
```

```rbel example=proper-01
(proper nil)
=> t
```

```rbel example=proper-02
(proper '(a . b))
=> nil
```

```rbel example=proper-03
(proper '(a b))
=> t
```

```rbel example=string-01
(string "foo")
=> t
```

```rbel example=mem-01
(mem 'b '(a b c))
=> (b c)
```

```rbel example=mem-02
(mem 'e '(a b c))
=> nil
```

```rbel example=mem-03
(mem \a "foobar")
=> "ar"
```

```rbel example=fn-01
((fn (x (o y)) y) 'a)
=> nil
```

```rbel example=fn-02
((fn (x (o y 'b)) y) 'a)
=> b
```

```rbel example=let-03
(let (x (o (y . z) '(a . b))) '(f)
    (list x y z))
=> (f a b)
```

```rbel example=mem-04
(mem 3 '(2 4 6 8) >)
=> (4 6 8)
```

```RBel pending=transcript-sname-01
> (sname '+)
plus
```

```rbel example=iflet-01
(iflet x nil      'foo
           '(a b c) (car x)
                    'bar)
=> a
```

```rbel example=map-04
(map (fn (x)
         (aif (cdr x) (car it)))
       '((a) (b c) (d e f) (g)))
=> (nil c e nil)
```

```rbel example=find-01
(find [= (car _) \a] 
        '("pear" "apple" "grape"))
=> "apple"
```

```rbel example=begins-01
(begins '(a b c d e) '(a b))
=> t
```

```rbel example=caris-01
(caris '(a b) 'a)
=> t
```

```rbel example=hug-01
(hug '(a b c d e))
=> ((a b) (c d) (e))
```

```rbel example=hug-02
(hug '(1 2 3 4 5) +)
=> (3 7 5)
```

```rbel example=with-01
(with (x 'a 
         y 'b) 
    (cons x y))
=> (a . b)
```

```rbel example=let-04
(let x 'a
    (with (x 'b
           y x)
      y))
=> a
```

```rbel example=keep-01
(keep odd '(1 2 3 4 5))
=> (1 3 5)
```

```rbel example=rem-01
(rem \a "abracadabra")
=> "brcdbr"
```

```rbel example=rem-02
(rem 4 '(5 3 1 2 4) >=)
=> (3 1 2)
```

```rbel example=set-01
(set x '((a . 1) (b . 2) (c . 3)))
=> ((a . 1) (b . 2) (c . 3))
```

```rbel example=get-present
(set x '((a . 1) (b . 2) (c . 3)))
(get 'a x)
=> (a . 1)
```

```rbel example=get-missing
(set x '((a . 1) (b . 2) (c . 3)))
(get 'z x)
=> nil
```

```rbel example=put-new
(set x '((a . 1) (b . 2) (c . 3)))
(put 'z 26 x)
=> ((z . 26) (a . 1) (b . 2) (c . 3))
```

```rbel example=put-existing
(set x '((a . 1) (b . 2) (c . 3)))
(put 'a 9 x)
=> ((a . 9) (b . 2) (c . 3))
```

```rbel example=rev-01
(rev "able")
=> "elba"
```

```rbel example=snap-01
(snap '(a b) '(1 2 3 4 5))
=> ((1 2) (3 4 5))
```

```rbel example=udrop-01
(udrop '(a b) '(1 2 3 4 5))
=> (3 4 5)
```

```rbel example=map-05
(map idfn '(a b c))
=> (a b c)
```

```rbel example=is-01
((is 'a) 'a)
=> t
```

```RBel pending=transcript-dyn-01
> (dyn snerg 'a 
    (foo))
a
```

```rbel example=list-05
(list 'a 'b)
=> (a b)
```

```rbel example=list-06
(list 'a (ccc (fn (c) 
                  (set cont c) 
                  'b)))
=> (a b)
```

```RBel pending=cont-01
(cont 'z)
=> (a z)
```

```RBel pending=cont-02
(cont 'w)
=> (a w)
```

```rbel example=ccc-01
(ccc (fn (c) 
         (dyn abort c 
           (do (abort 'a)
               (car 'b)))))
=> a
```

```rbel example=ccc-02
(ccc (fn (c) 
         (dyn err (fn (x) (c 'hello))
           (car 'b))))
=> hello
```

```rbel example=eif-01
(eif x (car 'a)
         'oops
         x)
=> oops
```

```rbel example=eif-02
(eif x (car '(a b))
         'oops
         x)
=> a
```

```rbel example=onerr-01
(onerr 'oops (car 'a))
=> oops
```

```rbel example=safe-01
(safe (car '(a b)))
=> a
```

```rbel example=safe-02
(safe (car 'a))
=> nil
```

```RBel pending=map-pending-01
(map literal (list nil "foo" car))
>
```

```rbel example=map-06
(map variable (list 'x (uvar) t))
=> (t t nil)
```

```rbel example=isa-01
((isa 'clo) map)
=> t
```

```rbel example=let-05
(let x '(a b c)
    (set (cadr x) 'z)
    x)
=> (a z c)
```

```RBel pending=set-pending-03
(set \a 5)
>
```

```RBel pending=quote-pending-01
(quote a b)
>
```

```RBel pending=let-06
(let x 'a
    (where x))
=> ((x . a) d)
```

```RBel pending=transcript-dyn-02
> (dyn x 'a
    (do (set x 'b) 
        x))
b
```

```rbel example=3-01
(3 '(a b c d))
=> c
```

```RBel pending=let-07
(let x '(a b c d)
    (set (3 x) 'z)
    x)
=> (a b z d)
```

```rbel example=let-08
(let x '(a b c) 
    (where (car x)))
=> ((a b c) a)
```

```rbel example=join-05
(join)
=> (nil)
```

```RBel pending=transcript-consa-01
> (consa 'z)
Error: mistype
```

```RBel pending=transcript-foo-02
> (foo '(b b))
Error: mistype
> (foo)  
a
```

```RBel pending=fn-pending-01
((fn (x y) x) 'a)
>
```

```RBel pending=fn-pending-02
((fn ((x y)) x) 'a)
>
```

```rbel example=fn-03
((fn (x (o y x)) y) 'a)
=> a
```

```RBel pending=fn-pending-03
((fn (f x|f) x) pair 'a)
>
```

```rbel example=number-as-function-early
(2 '(a b c))
=> b
```

```rbel example=map-07
(map function (list car append 'foo))
=> (prim clo nil)
```

```rbel example=map-08
(map (con 'yo) '(a b c))
=> (yo yo yo)
```

```rbel example=compose-01
((compose car cdr) '(a b c))
=> b
```

```rbel example=car-cdr-01
(car:cdr '(a b c))
=> b
```

```rbel example=map-09
(map ~cdr '((a) (a b c) (a b)))
=> (t nil nil)
```

```RBel pending=number-as-function-or
(2:or nil '(a b c))
=> b
```

```RBel pending=map-pending-02
(map ((combine and) car cdr)
       '((a . nil) (a . b) (nil . b)))
>
```

```rbel example=cand-01
((cand pair cdr) '(a b))
=> (b)
```

```rbel example=cor-01
((cor char pair) 'a)
=> nil
```

```rbel example=map-10
(map (upon '(a b c)) 
       (list car cadr cdr))
=> (a b (b c))
```

```rbel example=fuse-01
(fuse [list 'a _] '(1 2 3))
=> (a 1 a 2 a 3)
```

```rbel example=map-11
(map [pcase _
         no   'empty
         atom 'atom
              'pair]
       '(a nil '(b c)))
=> (atom empty pair)
```

```rbel example=match-01
(match '(a (b) c d) (list 'a pair 'c t))
=> t
```

```rbel example=split-01
(split (is \a) "frantic")
=> ("fr" "antic")
```

```rbel example=lit-03
(lit num (+ (t t) (t t t)) (+ () (t)))
=> 2/3
```

```rbel example=fraction-sum
(+ .05 (/ 19 20)) 
=> 1
```

```rbel example=len-01
(len "foo")
=> 3
```

```rbel example=pos-01
(pos \a "ask")
=> 1
```

```rbel example=map-12
(map charn "abc")
=> (97 98 99)
```

```rbel example=fraction-comparison
(> 3/4 2/3)
=> t
```

```rbel example=symbol-comparison
(< 'apple 'apply)
=> t
```

```rbel example=rfn-01
((rfn foo (x) (if (no x) 0 (inc:foo:cdr x))) '(a b c))
=> 3
```

```rbel example=afn-01
((afn (x) (if (no x) 0 (inc:self:cdr x))) '(a b c))
=> 3
```

```RBel pending=transcript-set-01
> (set x '(nil nil a b c))
(nil nil a b c)
> (wait (fn () (pop x)))
a
> x
(b c)
```

```rbel example=runs-01
(runs pint '(1 1 0 0 0 1 1 1 0))
=> ((1 1) (0 0 0) (1 1 1) (0))
```

```rbel example=tokens-01
(tokens "the age of the essay")
=> ("the" "age" "of" "the" "essay")
```

```rbel example=dups-01
(dups "abracadabra")
=> "abr"
```

```rbel example=consif-01
(consif (cadr '(a)) '(x y))
=> (x y)
```

```rbel example=check-01
(check (car '(1 2 3)) odd)
=> 1
```

```rbel example=check-02
(check (car '(1 2 3)) even)
=> nil
```

```rbel example=check-03
(check (car '(1 2 3)) even 2)
=> 2
```

```rbel example=let-09
(let x 'a
    (withs (x 'b
            y x)
      y))
=> b
```

```rbel example=tail-01
(tail [caris _ \-] "non-nil")
=> "-nil"
```

```rbel example=dock-01
(dock '(a b c))
=> (a b)
```

```rbel example=lastcdr-01
(lastcdr '(a b c))
=> (c)
```

```rbel example=last-01
(last '(a b c))
=> c
```

```RBel pending=transcript-set-02
> (set x '(a b c) y x)
(a b c)
> (set (cadr x) 'z)
z
> y
(a z c)
```

```RBel pending=transcript-push-01
> (push 'hello x)
(hello a z c)
> x
(hello a z c)
> y
(a z c)
```

```RBel pending=transcript-set-03
> (set x '((a)) y x)
((a))
> y
((a))
> (push 'hello (car x))
(hello a)
> y
((hello a))
```

```RBel pending=transcript-set-04
> (set x (newq))
(nil)
> (enq 'a x)
((a))
> (enq 'b x)
((a b))
> (deq x)
a
> x
((b))
```

```rbel example=let-10
(let x '(a b c)
    (zap cdr x)
    x)
=> (b c)
```

```rbel example=let-11
(let x '(1 2 3)
    (++ (car x) 10)       
    (-- (cadr x))
    x)
=> (11 1 3)
```

```rbel example=let-12
(let x '(a b c)
    (push 'z x)
    (pull 'c x)
    x)
=> (z a b)
```

```rbel example=let-13
(let x '(7 3 0 9 2 4 1)
    (pull 4 x >=)
    x)
=> (3 0 2 1)
```

```rbel example=let-14
(let s '("abc")
    (list (peek s) (peek s)))    
=> "aa"
```

```rbel example=let-15
(let s '("abc")
    (list (rdc s) (rdc s)))
=> "ab"
```

```rbel example=digit-01
(digit \a)
=> nil
```

```RBel pending=digit-pending-01
(digit \a i16)
>
```

```RBel pending=transcript-let-01
> (let x '(a) 
    (list x x))
(#1=(a) #1)
> (set x '(a #1=(b) #1 c))
(a #1=(b) #1 c)
> (id (2 x) (3 x))
t
```

```rbel example=read-01
(read '("[cons _ 'b]"))
=> (fn (_) (cons _ (quote b)))
```

```rbel example=escaped-string
"foo\"bar"
=> "foo\"bar"
```

```rbel example=mem-05
(mem \\ "foo\"bar")
=> nil
```

```RBel pending=quoted-03
'¦foo bar¦
=> ¦foo bar¦
```

```RBel pending=quoted-04
'for|2  
=> (t for 2)
```

```RBel pending=quoted-05
'a!b.c
=> (a (quote b) c)
```

```RBel pending=quoted-06
'!a
=> (upon (quote a))
```

```RBel pending=let-16
(let x '(a . b)
    (map .x (list car cdr)))
=> (a b)
```

```RBel pending=quoted-07
'a:b:c
=> (compose a b c)
```

```RBel pending=quoted-08
'x|~f:g!a
=> (t x ((compose (compose no f) g) (quote a)))
```

```RBel pending=transcript-bqex1-01
> (bqex1 '(x y z))
((quote (x y z)) nil)
```

```RBel pending=transcript-bqex1-02
> (bqex1 '(comma x))
(x t)
```

```RBel pending=transcript-bqex1-03
> (bqex1 '(comma-at x))
((splice x) t)
```

```RBel pending=let-pending-01
(let x '(a b c)
    `,@x)
>
```

```RBel pending=let-pending-02
(let x '(b c)
    `(a . ,@x))
>
```

```RBel pending=with-02
(with (x 'a y '(b))
    `(,x . ,@y))
=> (a . b)
```

```rbel example=bqex-01
(bqex '(bquote (comma (comma x))) nil)
=> ((list (quote bquote) (list (quote comma) x)) t)
```

```RBel pending=let-pending-03
(let x '(a b c)
       `,,x)
>
```

```RBel pending=decimal-number
1.5
=> 3/2
```

```rbel example=string-value
"foo"
=> "foo"
```

```RBel pending=transcript-let-02
> (let x '(a b c)
    (list x x))
(#1=(a b c) #1)
```

```rbel example=cons-03
(cons 'a 5)
=> (a . 5)
```

```RBel pending=transcript-let-03
> (let x '(a b c)
    (cons x x))
(#1=(a b c) . #1)
```

```rbel example=append-03
(append '(a b c) 5)
=> (a b c . 5)
```

```RBel pending=transcript-with-01
> (with (x "foo" y 'bar)
    (prn 'x x 'y y))
x "foo" y bar 
bar
```

```rbel example=drop-01
(drop 2 '(a b c d e))
=> (c d e)
```

```rbel example=nth-01
(nth 2 '(a b c d e))
=> b
```

```rbel example=number-as-function
(2 '(a b c))
=> b
```

```RBel pending=nchar-01
(nchar 65)  
=> \A
```

```rbel example=first-01
(first 2 '(a b c d e))
=> (a b)
```

```rbel example=catch-01
(catch 
    (throw 'a)
    (/ 1 0))
=> a
```

```rbel example=cut-01
(cut "foobar" 2 4)
=> "oob"
```

```RBel pending=cut-02
(cut "foobar" 2 -1)
=> "ooba"
```

```rbel example=let-17
(let x nil
       (each y '(a b c)
         (push y x))
       x)
=> (c b a)
```

```rbel example=flip-01
((flip -) 1 10)
=> 9
```

```rbel example=part-01
((part cons 'a) 'b)
=> (a . b)
```

```rbel example=trap-01
((trap cons 'a) 'b)
=> (b . a)
```

```RBel pending=map-13
(map (upon 3.5) (list floor ceil))
=> (3 4)
```

```rbel example=mod-01
(mod 17 3)
=> 2
```

```RBel pending=transcript-let-04
> (let x '(a b c)
    (whilet y (pop x)
      (pr y))
    x)
abcnil
```

```RBel pending=transcript-loop-01
> (loop x 1 (+ x 1) (< x 5) 
    (pr x))
1234nil
```

```RBel pending=transcript-let-05
> (let x '(a b c)
    (while (pop x)
      (pr x)))
(b c)(c)nilnil
```

```RBel pending=transcript-let-06
> (let x '(a b c d e)  
    (til y (pop x) (= y 'c)
      (pr y))
    x)
ab(d e)
```

```RBel pending=transcript-for-01
> (for x 1 10 
    (pr x))
12345678910nil
```

```RBel pending=transcript-repeat-01
> (repeat 3 
    (pr 'bang))
bangbangbangnil
```

```rbel example=let-18
(let x '(a b c d e)
    (poll (pop x) is!c)
    x)
=> (d e)
```

```rbel example=accum-01
(accum a
    (map (cand odd a) '(1 2 3 4 5)))
=> (1 3 5)
```

```RBel pending=nof-pending-01
(nof 10 (rand 10))
>
```

```rbel example=let-19
(let x '(a b c d e)
    (drain (pop x)))
=> (a b c d e)
```

```rbel example=let-20
(let x '(a b c d e)
    (drain (pop x) is!d))
=> (a b c)
```

```RBel pending=w-01
(^w 2+3i 3)
=> -46+9i
```

```RBel pending=let-21
(let x '(a b c d e)
    (wipe 2.x 4.x)
    x)
=> (a nil c nil e)
```

```rbel example=let-22
(let x '(a b c)  
    (list (pop x) x))
=> (a (b c))
```

```rbel example=let-23
(let x '(a b c)
    (pop (cdr x))
    x)
=> (a c)
```

```rbel example=let-24
(let x '(1 2 3 4 5)
    (clean odd x)
    x)
=> (2 4)
```

```rbel example=let-25
(let (x y z) '(a b c)
    (swap x y z)
    (list x y z))
=> (b c a)
```

```RBel pending=let-26
(let x '(a b c d e)
    (swap 2.x 4.x) 
    x)
=> (a d c b e)
```

```rbel example=adjoin-01
(adjoin 'a '(a b c))
=> (a b c)
```

```rbel example=adjoin-02
(adjoin 'z '(a b c))
=> (z a b c)
```

```rbel example=let-27
(let x '(a b c d e)
    (pushnew 'a x)
    (pushnew 'z x)
    x)
=> (z a b c d e)
```

```rbel example=dedup-01
(dedup "abracadabra")
=> "abrcd"
```

```rbel example=insert-01
(insert < 3 '(1 2 4 5))
=> (1 2 3 4 5)
```

```rbel example=sort-01
(sort < '(5 1 3 2 4))
=> (1 2 3 4 5)
```

```rbel example=sort-02
(sort (of > len) '((a b) (c) (d e) (f)))
=> ((a b) (d e) (c) (f))
```

```rbel example=best-01
(best > '(5 1 3 2 4))
=> 5
```

```rbel example=best-02
(best (of > len) '((a) (b c) (d e) (f)))
=> (b c)
```

```rbel example=max-01
(max 3 7 2 1)
=> 7
```

```rbel example=min-01
(min 3 7 2 1)
=> 1
```

```rbel example=map-14
(map upon.3 (list even odd))
=> (nil t)
```

```RBel pending=map-15
(map round '(-2.5 -1.5 -1.4 1.4 1.5 2.5))
=> (-2 -2 -1 1 2 2)
```

```RBel pending=transcript-from-01
> (from "foo"  
    (drain (read)))
(a b c)
```

```RBel pending=transcript-from-02
> (from "foo"
    (readall))
(a b c)
```

```RBel pending=transcript-to-01
> (to "example.bel"    
    (print '(def foo (x) (cons 'a x))))
nil
> (load "example.bel")
nil
> (foo 'b)
(a . b)
```

```rbel example=record-01
(record
    (pr 'what)
    (pr \ )
    (pr "he said"))
=> "what he said"
```

```rbel example=prs-01
(prs 'what \ "he said")
=> "what he said"
```

```RBel pending=transcript-set-05
> (set a (array '(2 3) 0))
(lit arr (lit arr 0 0 0) (lit arr 0 0 0))
```

```RBel pending=transcript-a-02
> (a 1 1)
0
```

```RBel pending=transcript-a-03
> (a 1)
(lit arr 0 0 0)
```

```RBel pending=transcript-session-01
> (++ (a 1 1) 5)
5
> a
(lit arr (lit arr 5 0 0) (lit arr 0 0 0))
```

```RBel pending=transcript-swap-01
> (swap (a 1) (a 2))
(lit arr 5 0 0)
> a
(lit arr (lit arr 0 0 0) (lit arr 5 0 0))
```

```RBel pending=transcript-set-06
> (set k (table '((a . b) (c . d))))
(lit tab (a . b) (c . d))
```

```RBel pending=transcript-k-01
> (k 'a)
b
> (k 'z)
nil
> (map k '(a c))
(b d)
```

```RBel pending=transcript-set-07
> (set k!a 1 k!z 2)
2
> k
(lit tab (z . 2) (a . 1) (c . d))
```

```RBel pending=transcript-tabrem-01
> (tabrem k 'z)
((a . 1) (c . d))
> k
(lit tab (a . 1) (c . d))
```

```RBel pending=transcript-set-08
> (set p (make point))
(lit tab (x . 0) (y . 0))
```

```RBel pending=transcript-set-09
> (set q (make point x 1 y 5))
(lit tab (x . 1) (y . 5))
```

```RBel pending=transcript-p-x-01
> p!x
0
> (++ p!x)
1
> (swap p!x p!y)
1
> p
(lit tab (x . 0) (y . 1))
```

```RBel pending=transcript-above-01
> (above q p (make point))
t
```

```rbel example=reverse-list
(rev '(a b c))
=> (c b a)
```

```rbel example=add-integers
(+ 2 3)
=> 5
```

```rbel example=append-lists
(append '(a b) '(c d))
=> (a b c d)
```
