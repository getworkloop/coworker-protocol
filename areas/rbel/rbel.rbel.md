# The RBel "language"

### By Randall Bennett 29 Nov 2026

If Coworker Protocol (CWP) is the operating system for AI, software and people to work together, RBel is the programming language we use to work with it. Here, we're going to define the lowest level definition of RBel.

Paul Graham's Bel language is the sole source of inspiration for the tactical syntax and norms we follow in RBel (or Readable Bel, pronounced "Rebel"). If something isn't defined in RBel, default to Bel. If something isn't defined in Bel, use your best judgment.

Credits also to Donald Knuth for his literate programming style, and my first exposure to literate programming was literate CoffeeScript, so shout out to them.

Paul Graham's original Bel source was released with an accompanying guide explaining the source code of the actual language. He also described two phases, a formal phase where the language is defined, and an implementation phase where the actual language could be used by a computer. PG stopped at the formal phase intentionally, to try to define the purest form of the language without being limited by efficient implementations that run on regular computers.

We think similar to PG's interpretation that McCarthy's formal and implementation phases were an accident, we think PG's guide and syntax separation is an accident that can serve as the foundation for our language. RBel at its core is designed to have a single source of truth where AI, software, and humans can all understand and agree on both the strategic ideas behind a bit of information, as well as the tactical execution of the actual code.

I didn't intend to create RBel at all. CWP is only implemented in RBel because every time I tried to implement it another way, I found that I lacked the expressive power to encourage strategic precision while still encouraging tactical ambiguity. An example of Bel's great usage of its own form of tactical ambiguity is how it represents numbers. There is no number type in Bel. Instead, a number is made up as a series of `t` values in a list.

```rbel example=bel-number-representation pending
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

```rbel example=bel-arithmetic pending
(* 2/3 2/3)
=> 4/9

(+ 0.1 0.2)
=> 0.3
```

We're doing a similar thing, but unlike 2019 when PG released Bel, we have large language models that can help build the implementation phase alongside the formal phase without the two causing cross contamination (I hope). While I've been writing the preceding text, GPT 6.2 Astra on max reasoning effort has been busy taking a simple call `(nof 10 (rand 10))` and optimizing it from its original interpreted state at about 5 seconds to under 1ms. Obviously we intend to get it to be faster than that, but the point is I'm not writing the compiler / interpreter, GPT is, and it's writing it in RBel and turning that into Web Assembly.

We will not be redefining Bel... PG's bel source is included as an RBel source for convenience and as an origin code tree, we'll mostly focus on the conventions that make RBel unique, which mostly has to do with the literate programming style we're using.

## The syntax

RBel only has two real concepts: Blocks and directives. Prose blocks are what you're reading now... they're not meant to be interpreted literally and serve as strategic guiding information for judgement in creation and maintainance of "interpreted blocks."

Interpreted blocks fit into a markdown fence like this:

```rbel
This is an rbel interpreted block with no directives.
```

```rbel type=string pending
This is a sample of a disabled string block.
```

```rbel type=code pending
(prn "This is an sample of a disabled code block.")
```

```rbel type=example pending
(list "This is a sample of a disabled example block.")
=> ("This is an sample of a disabled example block.")
```

Directives are a series of key/value properties on the same line as that describe how an interpreter should actually process a block.

### Directives
`id=$SLUG` - Identify a block by a specific slug.
`bind=$VARNAME` - Bind the last evaluatable expression to a variable named `$VARNAME` in the scope of the page.
`type=prose` - Blocks which are plain text used to describe strategy. Normally, prose is is inferred as each heading, with a slugified version of the heading or an explicit id defined in {#$SLUG} available for references.
`type=string` - A block that can be used in code as well as explaining an idea. Almost always used with bind.
`type=code` - A block of bel code which should be evaluated.
`example` - A block that illustrates an expression and its expected result. Normal document execution skips it.
`pending` - A block which has been disabled.

## Blocks

### Prose blocks

Prose blocks are what you're reading right now. They are intended to explain the strategy and intent behind an idea, and explain it as precisely as is reasonable without limiting the executional ability of others to tactically interpret the instructions in the best possible way. Prose blocks are never exposed to other blocks... they serve as strategic explanation and should necessarily not be used during tactical execution.

While you can create prose blocks using fences, I'm not sure why you'd do that.

```rbel type=prose pending
## Sample prose block
This is a block that would never get shown anywhere.
```

### String blocks

Commonly, coworkers need a way to describe information as prose that can be used by code. For that, we use string blocks.

```rbel string bind=string-block pending
This is a string block. We anticipate editors will display it as a "fancy" kind of code block that renders more like markdown than monospaced code. It creates a bit of "semi-tactical" prose, where the prose directly influences execution.
```

LLM prompts would be the most obvious example. We expect most string blocks will also use the `bind=var-name` directive to bind the string to a specific variable name in the document.

String interpolation is available using mustache brackets ({{$EXPRESSION}}). This gets evaluated like any other code block.

```rbel string bind=interpolated-string-block pending
This is a sample of an interpolated {{"string"}} block.
```

### Code blocks

Code blocks are bel expressions that evaluate and run on computers. Just like string blocks, you use code fences to define them.

```rbel type=code name=code-block bind=sample-number pending
(+ 1 1)
```

In the above case, we'd evaluate the block, and because we used bind, future blocks in the page would also have the result available.

```rbel type=code pending
(+ sample-number sample-number)
```

When you run an RBel document, evaluate its code blocks in document order. Within a code block, evaluate the Bel expressions in order. The if you're binding a block, you'll bind the return the value of its last expression.

### Example directive

Tactical examples can help reduce strategic ambiguity, but we don't want them to run during normal program operations.

```rbel type=code example pending
(prn "Running checks...")
```

It's possible to use example blocks as tests too. When you have an expression, some form of `>` operator, and then another expression (the way the REPL would represent it) serves as both an illustration as well as a test.

The `=>` operator is the "true" operator.

```rbel type=code example pending
(+ 1 1)
=> 2
```

The `~=>` is the false operator.

```rbel type=code example pending
(+ 1/10 1/5)
~=> 0.30000000000000004
```

The `err>` operator is the "expected error" operator.

```rbel type=code example pending
(/ 1 0)
err> "Error: Cannot divide by zero."
```

We expect the example blocks serve as readable versions of software tests.

### Pending directive

Any block with a `pending` directive will never evaluate. It's similar to commenting out a block of code.

## File conventions

Uppercased filenames mean "this is a conventional file that can be read by other tools. "`MAIN.rbel.md` is the primary RBel entry point for the directory that contains it. When a directory is explicitly selected as an RBel entry point, its immediate `MAIN.rbel.md` file will be the file that is evaluated first.

### Importing and exporting

**Pending.** The forms below describe the draft module interface.

`import` is provided by RBel to make it simple to share data amongst files. If the target is a directory, select its `MAIN.rbel.md` using the entry point convention above. (In CWP, we overwrite this function to enable `cwp://` style ref paths).

`export` is how you provide the data to other files. Necessarily, import and export rely on tables to operate. That means by providing Bel tables, other files can import knowing they're going to get a key/value pair to use.

```rbel type=code pending
(export 'f value)
(export table)
```
If you provide one argument, you can assemble your own table, or table-like thing for use with others.

## Document execution

An RBel document follows the same evaluation rules as a Bel document. `load` reads one top-level form, evaluates it with `bel`, then reads the next form. Inside a form, `evcall` evaluates the operator, then `evcall2` evaluates the arguments left to right before applying the function. Nested calls finish before evaluation moves on to the next argument. You can read more in the original Bel source.

### Data sharing conveniences

**Pending.**

`import` and `export` give us convenient ways of expressing data sharing rules, and we have some utilities that make working with them simpler.

`let-from` is a macro that allows you to destructure values from a table and use them. That means you'll probably use it with import a lot.


The pending runtime block below contains evaluator support for `let-from`.

### Starting the evaluator

Rust reads the `rbel runtime` and `rbel code bootstrap` blocks from the
Bel reference in source order, then loads the runtime blocks below.
These blocks supply the definitions and bridges needed to start Bel-in-Bel.
After startup, Bel-in-Bel runs the reference's active code blocks in source
order. A `code bootstrap` block runs in both stages, with separate bindings
in each evaluator. A `runtime` block runs only at startup. Pending blocks
are skipped in both stages.

```rbel code
(load "bel.rbel.md")
```

```rbel code runtime pending
(def rbel-lexical-function (parameters expression)
  (list '(lit prim list) ''lit ''clo 'scope
        (list 'quote parameters) (list 'quote expression)))

(def rbel-expand-let-from (names table . body)
  (if (no body)
      (err 'let-from-needs-a-body)
      (list (rbel-lexical-function
              (list names)
              (reduce (fn (first rest)
                        (list (rbel-lexical-function (list (list vmark (join))) rest)
                              first))
                      body))
            (list '(lit prim rbel-let-from-values) (list 'quote names) table))))

(def rbel-let-from-values (names table)
  (map (fn (name)
         (aif (get name table id)
              (cdr it)
              (err (list 'missing-key name))))
       names))

(set bootstrap-primitives
     (append (list (join 'rbel-expand-let-from rbel-expand-let-from)
                   (join 'rbel-let-from-values rbel-let-from-values))
             bootstrap-primitives))
```
```rbel code pending
(set let-from '(lit mac (lit prim rbel-expand-let-from)))
```
