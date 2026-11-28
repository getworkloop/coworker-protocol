# The RBel "language"

### By Randall Bennett 25 Nov 2026

If Coworker Protocol (CWP) is the operating system for AI, software and people to work together, RBel is the assembly, and agent harnesses are the programming language. Here, we're going to define the lowest level definition of RBel. 

Paul Graham's Bel language is the sole source of inspiration for the tactical syntax and norms we follow in RBel (or Readable Bel, pronounced "Rebel"). Donald Knuth would be the other inspirational parent, as we're heavily influenced by his literate programming style. And if we're being precise, my first exposure to literate programming was literate CoffeeScript, so shout out to them.

Paul Graham's original Bel source was released with an accompanying guide explaining the source code of the actual language. He also described two phases, a formal phase where the language is defined, and an implementation phase where the actual language could be used by a computer. PG stopped at the formal phase intentionally, to try to define the purest form of the language without being limited by efficient implementations that run on regular computers.

We think similar to PG's interpretation that McCarthy's formal and implementation phases were an accident, we think PG's guide and syntax separation is an accident that can serve as the foundation for our language. RBel at its core is designed to have a single source of truth where AI, software, and humans can all understand and agree on both the strategic ideas behind a bit of information, as well as the tactical execution of the actual code.

I didn't intend to create RBel at all. CWP is only implemented in RBel because every time I tried to implement it another way, I found that I lacked the expressive power to encourage strategic precision while still encouraging tactical ambiguity. An example of Bel's great usage of its own form of tactical ambiguity is how it represents numbers. There is no number type in Bel. Instead, a number is made up as a series of `t` values in a list.

```RBel pending=bel-number-representation
(lit num (+ (t t) (t t t)) (+ () (t)))
=> 2/3

(lit num (+ (t t t) (t)) (+ () (t)))
=> 3

(lit num (+ () (t)) (+ (t) (t)))
=> +i

(lit num (+ () (t)) (+ (t t) (t)))
=> +2i
```

Luckily, we can just use the regular forms: `2/3`, `3`, `+i`, and `+2i` when we're writing Bel, but under the hood what's happening is we're expressing the intent (a word I'll use frequently) without expressing tactically how it ends up. That means whether the computer stores `2/3` as two ints, a float, whatever, we don't care because we're just trying to express the intent, which is a fraction. When we multiply two fractions together, we get the same result as multiplying two fractions, we don't care how the computer computed it, the AI generated it, or the person calculated it.

```RBel pending=bel-arithmetic
(* 2/3 2/3)
=> 4/9

(+ 0.1 0.2)
=> 0.3
```

We're doing a similar thing, but unlike 2019 when PG released Bel, we have large language models that can help build the implementation phase alongside the formal phase without the two causing cross contamination (I hope). While I've been writing the preceding text, GPT 6.2 Astra on max reasoning effort has been busy taking a simple call `(nof 10 (rand 10))` and optimizing it from its original interpreted state at about 5 seconds to under 1ms. Obviously we intend to get it to be faster than that, but the point is I'm not writing the compiler / interpreter, GPT is, and it's writing it in RBel and turning that into Web Assembly.

We will not be redefining Bel... PG's bel source is included as an RBel source for convenience and as an origin code tree, we'll mostly focus on the conventions that make RBel unique, which mostly has to do with the literate programming style we're using.

## The syntax

RBel really only has five kinds of unique syntax. They are the blocks:  prose, string, code, and example, and then the assignment variant of each block.

### Prose blocks

Prose blocks are naturally what you're reading right now. They are intended to explain the strategy and intent behind an idea, and explain it as precisely as is reasonable without limiting the executional ability of others to tactically interpret the instructions in the best possible way. Prose blocks are never exposed to other blocks... they serve as strategic explanation and should necessarily not be used during tactical execution.

All the other blocks are code fenced markdown blocks that use backquotes and rbel to start the block.

### String blocks

What about scenarios where you want to use text both as strategy and tactics? While rare, this does happen... especially in the case of LLM prompts.

```RBel pending=string-block
This is a string block. We anticipate editors will display it as a "fancy" kind of code block that renders more like markdown than monospaced code. It creates a bit of "semi-tactical" prose, where the prose directly influences execution.
```

Today, we don't define string interpolation in these blocks, but I anticipate in a future release we will.

### Code blocks

As their name implies, code blocks are bits of bel expressions that evaluate and run on computers. Just like string blocks, you use code fences to define them.

```RBel pending=code-block
(+ 1 1)
; => 2
```

When you run an RBel program, the above block evaluates. That means the above blocks evaluate during every RBel program.

### Example blocks

Evaluating code used to demonstrate tactical ideas probably isn't the best use of resources. But, most of the time tactical examples can help reduce strategic ambiguity, so while we don't want them to use resources all of the time, we do want them to be around and use resources some of the time. That's why we have example blocks:

```RBel pending=example-block
(prn "Running checks...")
```

Example blocks are just like code blocks, except they only run during `rbel check` or `rbel test`. When you run `rbel check`, the above block actually generates the `"Running checks..."` string you see in `stderr`.

Example blocks do have some special syntax to make them more useful to read and work with as tests.

When you have an expression, some form of `>` operator, and then another expression (the way the REPL would represent it) this serves as both an illustration as well as a test. 

The `=>` operator is the "true" operator.

```RBel pending=equal-example
(+ 1 1)
=> 2
```

The `~=>` is the false operator.

```RBel pending=different-example
(+ 1/10 1/5)
~=> 0.30000000000000004
```

The `err>` operator is the "expected error" operator.

```RBel pending=error-example
(/ 1 0)
err> "Error: Cannot divide by zero."
```

We expect the example blocks serve as readable versions of software tests.

### Assignment block variants

In all the prior examples, each block evaluates in the context of the page it is written. If we're successful, you should be able to use a repl and copy and paste an entire file, and it would execute just like it would in a normal program.

For string blocks in particular, evaluating a string and not assigning it to anything is pretty worthless, right? That's why we have assignment blocks. To use an assignment block, just add an `=` to the code fence tag.

For instance this string block:

```RBel pending=string-assignment-example
This is an example of an assignment string block
```

Could similarly be written:  

```RBel pending=assignment-equivalent
(def string-assignment-example "This is an example of an assignment string block")
```

The tag after equals puts it in the scope of the page. That works for all block types, which is how we recommend defining things generally since it makes it really convenient to explain something, define it as code, and then reuse it later.

## File conventions

The most important file convention is that the last expression on the page returns. In practice that means you'll probably do a lot of explaining, and then the expression that actually needs to "run" will be the final expression.



## Development of the thing

This is the section i'm using to work with our assistant on how the language works.

```RBel code=dev-nil
nil
```

```RBel code=dev-t
t
```

```RBel code=dev-char
\a
```

```RBel code=dev-pair
'(\a . nil)
```

```RBel code=dev-join
(join \a nil)
```



## Output to `rbel` cmd
```RBel code
(list 1 2 3 4 "yay")
```

## Document scanner

The host gives this scanner the document as Bel characters. It returns
`(kind name line body)` for each RBel block, in source order. A missing name is
`nil`; the line is the first line of the body. Other Markdown, including
`RBel pending` blocks, is ignored.

```rbel code
(def rb-reverse (xs out)
  (if xs (rb-reverse (cdr xs) (join (car xs) out)) out))
(def rb-pair (a b) (join a (join b nil)))
(def rb-triple (a b c) (join a (join b (join c nil))))
(def rb-quad (a b c d) (join a (join b (join c (join d nil)))))
(def rb-next-digit (digit digits)
  (if (id digit (car digits)) (car (cdr digits))
    (rb-next-digit digit (cdr digits))))
(def rb-carry (digits)
  (if digits
    (if (id (car digits) \9)
      (join \0 (rb-carry (cdr digits)))
      (join (rb-next-digit (car digits) "0123456789") (cdr digits)))
    "1"))
(def rb-increment (digits)
  (rb-reverse (rb-carry (rb-reverse digits nil)) nil))
(def rb-equal (a b)
  (if a
    (if b (if (id (car a) (car b)) (rb-equal (cdr a) (cdr b)) nil) nil)
    (if b nil t)))
(def rb-prefix (a b)
  (if a
    (if b (if (id (car a) (car b)) (rb-prefix (cdr a) (cdr b)) nil) nil)
    t))
(def rb-drop (a b)
  (if a (rb-drop (cdr a) (cdr b)) b))
(def rb-space (c)
  (if (id c \sp) t (id c \tab)))
(def rb-blank (xs)
  (if xs (if (rb-space (car xs)) (rb-blank (cdr xs)) nil) t))
(def rb-empty-body (xs)
  (if xs
    (if (if (rb-space (car xs)) t
          (id (car xs) \lf) t
          (id (car xs) \cr) t nil)
      (rb-empty-body (cdr xs)) nil)
    t))
(def rb-skip-space (xs)
  (if xs (if (rb-space (car xs)) (rb-skip-space (cdr xs)) xs) nil))
(def rb-trim (xs)
  (rb-reverse (rb-skip-space (rb-reverse (rb-skip-space xs) nil)) nil))
(def rb-take-line (xs out)
  (if xs
    (if (id (car xs) \lf)
      (join (rb-reverse (join \lf out) nil) (cdr xs))
      (rb-take-line (cdr xs) (join (car xs) out)))
    (join (rb-reverse out nil) nil)))
(def rb-drop-last (xs)
  (rb-reverse (cdr (rb-reverse xs nil)) nil))
(def rb-last-is (xs c)
  (if xs (if (cdr xs) (rb-last-is (cdr xs) c) (id (car xs) c)) nil))
(def rb-line-text (line)
  (let no-lf (if (rb-last-is line \lf) (rb-drop-last line) line)
    (if (rb-last-is no-lf \cr) (rb-drop-last no-lf) no-lf)))
(def rb-indent (xs count)
  (if xs
    (if (id (car xs) \sp)
      (if (rb-three count) nil (rb-indent (cdr xs) (join t count)))
      xs)
    nil))
(def rb-three (xs)
  (if xs (if (cdr xs) (if (cdr (cdr xs)) t nil) nil) nil))
(def rb-run (xs mark out)
  (if xs
    (if (id (car xs) mark)
      (rb-run (cdr xs) mark (join mark out))
      (join out xs))
    (join out nil)))
(def rb-at-least (need have)
  (if need (if have (rb-at-least (cdr need) (cdr have)) nil) t))
(def rb-fence (line)
  (let content (rb-indent (rb-line-text line) nil)
    (if content
      (if (if (id (car content) (code-char 96)) t (id (car content) \~))
        (let run (rb-run content (car content) nil)
          (if (rb-three (car run))
            (rb-triple (car content) (car run) (cdr run)) nil))
        nil)
      nil)))
(def rb-header (info)
  (if (rb-equal info "rbel code") (rb-pair 'code nil)
    (rb-equal info "rbel string") (rb-pair 'string nil)
    (rb-equal info "rbel example") (rb-pair 'example nil)
    (rb-prefix "rbel code=" info)
      (rb-pair 'code (rb-drop "rbel code=" info))
    (rb-prefix "rbel string=" info)
      (rb-pair 'string (rb-drop "rbel string=" info))
    (rb-prefix "rbel example=" info)
      (rb-pair 'example (rb-drop "rbel example=" info))
    (rb-prefix "rbel" info) (err "unsupported rbel fence")
    nil))
(def rb-member (value xs)
  (if xs (if (id value (car xs)) t (rb-member value (cdr xs))) nil))
(def rb-name-tail (xs)
  (if xs
    (if (rb-member (car xs) "abcdefghijklmnopqrstuvwxyz0123456789-")
      (rb-name-tail (cdr xs)) nil)
    t))
(def rb-valid-name (xs)
  (if xs
    (if (rb-member (car xs) "abcdefghijklmnopqrstuvwxyz")
      (rb-name-tail (cdr xs)) nil)
    nil))
(def rb-used-name (name rows)
  (if rows
    (let row (car rows)
      (if (if (id (car row) 'example) nil
            (rb-equal name (car (cdr row))) t nil)
        t (rb-used-name name (cdr rows))))
    nil))
(def rb-check-header (header rows)
  (if header
    (let name (car (cdr header))
      (if name
        (if (rb-valid-name name)
          (if (if (id (car header) 'example) nil (rb-used-name name rows))
            (err 'duplicate-rbel-block-name) header)
          (err 'invalid-rbel-block-name))
        header))
    nil))
(def rb-close (line opening)
  (let fence (rb-fence line)
    (if fence
      (if (id (car fence) (car opening))
        (if (rb-at-least (car (cdr opening)) (car (cdr fence)))
          (rb-blank (car (cdr (cdr fence)))) nil)
        nil)
      nil)))
(def rb-append-reverse (xs out)
  (if xs (rb-append-reverse (cdr xs) (join (car xs) out)) out))
(def rb-body (source line opening out)
  (if source
    (let row (rb-take-line source nil)
      (if (rb-close (car row) opening)
        (rb-triple (rb-reverse out nil) (cdr row) line)
        (rb-body (cdr row) (rb-increment line) opening
          (rb-append-reverse (car row) out))))
    (err 'unclosed-rbel-fence)))
(def rb-scan-document (source)
  (rb-scan-lines source "1" nil))
(def rb-string-body (body)
  (if (rb-last-is body \lf)
    (let without-lf (rb-drop-last body)
      (if (rb-last-is without-lf \cr)
        (rb-drop-last without-lf) without-lf))
    body))
(def rb-scan-lines (source line out)
  (if source
    (let row (rb-take-line source nil)
      (let fence (rb-fence (car row))
        (if fence
          (let header (rb-check-header
                        (rb-header (rb-trim (car (cdr (cdr fence))))) out)
            (let body (rb-body (cdr row) (rb-increment line) fence nil)
              (if (if header (rb-empty-body (car body)) nil)
                (err 'empty-rbel-block)
                (rb-scan-lines (car (cdr body))
                (rb-increment (car (cdr (cdr body))))
                (if header
                  (join (rb-quad (car header) (car (cdr header))
                                 (rb-increment line)
                                 (if (id (car header) 'string)
                                   (rb-string-body (car body)) (car body))) out)
                  out)))))
          (rb-scan-lines (cdr row) (rb-increment line) out))))
    (rb-reverse out nil)))
```

```rbel example=document-scanner-code
(rb-scan-document "A note
~~~rbel code
nil
~~~")
=>
((code nil "3" "nil
"))
```

```rbel example=document-scanner-pending
(rb-scan-document "~~~RBel pending=idea
nil
~~~
~~~rbel string=message
hello
~~~")
=>
((string "message" "5" "hello"))
```

```rbel example=document-scanner-empty-pending
(rb-scan-document "~~~RBel pending=idea
~~~")
=>
nil
```

```rbel example=document-scanner-width-and-indent
(rb-scan-document "   ~~~~rbel code=entry
~~~
nil
  ~~~~~
")
=>
((code "entry" "2" "~~~
nil
"))
```

```rbel example=document-scanner-order
(rb-scan-document "~~~rbel code
t
~~~
Some prose.
~~~rbel example=check
t
\=>
t
~~~")
=>
((code nil "2" "t
") (example "check" "6" "t
\=>
t
"))
```
