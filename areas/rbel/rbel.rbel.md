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

When you run an RBel document, evaluate its code blocks in document order. Within a code block, evaluate the Bel expressions in order. The block returns the value of its last expression.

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

The name after `=` receives the block's value in the current document's environment. For `rbel code=name`, evaluate the code block first, then bind the value of its last expression to `name`. Later blocks in the same document can use that name.

## File conventions

`MAIN.rbel.md` is the primary RBel entry point for the directory that contains it. When a directory is explicitly selected as an RBel entry point, resolve it to `MAIN.rbel.md` directly inside that directory. A directory without that file has no default RBel entry point. An explicit file path selects that file.

The most important file convention is that the last expression on the page returns. In practice that means you'll probably do a lot of explaining, and then the expression that actually needs to "run" will be the final expression.

### Importing a document

`import` resolves a relative path from the directory containing the importing document. If the target is a directory, select its `MAIN.rbel.md` using the entry point convention above. A host can supply a resolver for other references, including CWP references.

Evaluate the imported document's code blocks in order in its own environment and return its final value. Definitions stay in that environment. The caller can bind the returned value to a name of its choosing. Example blocks run during checks. Bel's `load` retains its plain Bel source behavior.

The host checks read authority for the resolved source before making its contents available to the evaluator. A denied read stops the import before the target is evaluated.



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
\a
```

## Document execution

`let-from` evaluates its table expression once and binds the requested symbol keys
for the body. A missing key is an error. A key with value `nil` counts as present.
The final body expression supplies the result.

The bootstrap loads the `rbel runtime` block below as evaluator support.
`import` delegates source access to the host.

```rbel runtime
(def rbel-body (body environment stack results machine)
  (if (no (cdr body))
      (mev (cons (list (car body) environment) stack) results machine)
      (mev (cons (list (car body) environment)
                 (fu (s r m)
                   (rbel-body (cdr body) environment s (cdr r) m))
                 stack)
           results machine)))

(def rbel-let-from ((names table . body) environment stack results machine)
  (if (no body)
      (sigerr 'let-from-needs-a-body stack results machine)
      (mev (cons (list table environment)
                 (fu (s r m)
                   (let entries
                        (map (fn (name)
                               (aif (get name (car r) id)
                                    it
                                    (err (list 'missing-key name))))
                             names)
                     (rbel-body body (append entries environment) s (cdr r) m)))
                 stack)
           results machine)))

(def rbel-import (arguments environment stack results machine)
  (if (and arguments (no (cdr arguments)))
      (mev (cons (list (car arguments) environment)
                 (fu (s r m)
                   (mev s (cons (rbel-host-import (car r)) (cdr r)) m))
                 stack)
           results machine)
      (sigerr 'import-needs-one-reference stack results machine)))
```
