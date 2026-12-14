# The RBel "language"

### By Randall Bennett 29 Nov 2026

RBel is a programming language built for people, ai, and software to work together.

If Coworker Protocol (CWP) is the operating system for AI, software and people to work together, RBel is the programming language we use to work with it. Here, we're going to define the lowest level definition of RBel.

RBel builds on Paul Graham’s Bel and uses Lisp’s parenthesized calls.
RBel defines its own vocabulary. You can call Bel operations directly
through `bel/*`, even when the same name means something different in RBel.

Credits also to Donald Knuth for his literate programming style, and my first exposure to literate programming was literate CoffeeScript, so shout out to them.

Paul Graham's original Bel source was released with an accompanying guide explaining the source code of the actual language. He also described two phases, a formal phase where the language is defined, and an implementation phase where the actual language could be used by a computer. PG stopped at the formal phase intentionally, to try to define the purest form of the language without being limited by efficient implementations that run on regular computers.

```rbel code
(load "bel.rbel.md")
(load "stdlib.rbel.md")
```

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


## Startup and loading

Every run starts with Bel, RBel, and the standard library available. Standard
library names use the `std/` namespace. Documents, stdin, CLI expressions,
and interactive sessions share this environment without a setup block or
`!load` directive. Startup installs definitions without opening external
resources.

`load` is available for explicitly loading other code. It evaluates forms in
order in the caller's shared environment. A plain `.bel` file supplies forms
directly; an `.rbel.md` file supplies its active code blocks. Ordinary loads
skip examples and pending blocks. A successful `load` returns `nil`.

Resolve relative loads from the file containing the load. Anonymous code
uses the active document, or the working directory when there is no active
document. When the bare name `rbel.rbel.md` has no local file, use the bundled
copy and its bundled dependencies. Explicit loads can still replace existing
definitions and follow the shared assignment rules below.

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

Here's our actual reader for blocks.

```rbel code runtime
(def rbel/run-example? (context)
  (id context 'example))

(def rbel/expectation-error (actual expectation)
  (rbel/repl-flatten
    (list (if (id (car expectation) 'equal) "Expected " "Expected a value different from ")
          (rbel/print-text (cadr expectation))
          (join \lf "Actual   ")
          (rbel/print-text actual))))

(def rbel/example-result (value expectation)
  (if (no expectation)
        (list 'generated value)
      (id (if (= value (cadr expectation)) t nil)
          (id (car expectation) 'equal))
        (list 'checked value)
      (list 'mismatch (rbel/expectation-error value expectation))))

(def rbel/evaluate-form (kind form expectation)
  (let show (and (id kind 'code) (document-output-p form))
    (let outcome (rbel/repl-host 'evaluate kind form)
      (let value (cadr outcome)
        (if (id (car outcome) 'error)
              (list (if expectation 'mismatch 'error) value)
            (id kind 'code)
              (list (if show 'visible 'quiet) value)
            (rbel/example-result value expectation))))))
```

Directives are a series of key/value properties on the same line as that describe how an interpreter should actually process a block.

### Directives
`id=$SLUG` - Identify a block by a specific slug.
`bind=$VARNAME` - Bind the block value to `$VARNAME` in the shared loading environment.
`type=prose` - Blocks which are plain text used to describe strategy. Normally, prose is is inferred as each heading, with a slugified version of the heading or an explicit id defined in {#$SLUG} available for references.
`type=string` - A block that can be used in code as well as explaining an idea. Almost always used with bind.
`type=code` - A block of bel code which should be evaluated.
`example` - A block that illustrates an expression and can specify an expected result. Normal document execution skips it. Example-mode loads run it.
`pending` - A block which has been disabled.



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

A string block preserves its body literally, including indentation and the
newline before its closing fence. It does not parse Bel forms or expand
`{{...}}`. An empty body binds `nil`, Bel's empty string. `type=string` and
`string` select the same block kind.

LLM prompts would be the most obvious example. We expect most string blocks will also use the `bind=var-name` directive to bind the string to a specific variable name in the document.

The draft syntax for interpolation in string blocks is `{{expression}}`. The expression is evaluated in the document's scope and its string value is inserted into the surrounding text.

```rbel string bind=interpolated-string-block pending
This is a sample of an interpolated {{"string"}} block.
```

**TODO:** Support the same interpolation syntax in quoted strings inside code blocks. For example, if `northfield` is bound to `"cwp://office.northfield.example"`, `"{{northfield}}/participants"` should evaluate to `"cwp://office.northfield.example/participants"`.

### Code blocks

Code blocks are bel expressions that evaluate and run on computers. Just like string blocks, you use code fences to define them.

```rbel type=code name=code-block bind=sample-number pending
(+ 1 1)
```

In the above case, we'd evaluate the block, and because we used bind, future blocks in the page would also have the result available.

```rbel type=code pending
(+ sample-number sample-number)
```

When you run an RBel document, evaluate its code blocks in document order.
Within a code block, evaluate the Bel expressions in order. `bind=name`
assigns the last expression's result to that name after successful execution;
an empty code block binds `nil`. An error leaves the binding unchanged, while
any earlier expressions retain their effects.

`bind=` takes one symbol and is separate from the block's ID or diagnostic
label. It is supported on string and ordinary code blocks. Blocks marked
`pending` neither execute nor bind a value. Bindings use the same shared
global assignment and ownership rules as `set`, described below.

In the REPL, a string block or a code block with `bind=` waits for its closing
fence. This lets several submissions supply one block. Saving an open block
preserves the submitted text; loading that completed file uses the same
binding rules. Ordinary code blocks still execute on each submission.

### Choosing what a document shares

By default, a new top-level name belongs to the shared environment. This
keeps Bel's interactive workflow intact. You can try a definition at the
REPL, move it into a file, then load the file and call or replace it by
the same name. For instance, Abracadabra loads `host.rbel.md` and calls
`abracadabra/open` directly. Use `set-local` or `def-local` when only a
few helpers need to stay private.

For a library with many helpers, declare its namespace once before the
definitions. In this example the caller can use `palette/current` and
`palette/read`. The name `color` stays in the document.

```rbel code pending
(namespace palette)
(set color 'blue)
(def palette/current () color)
(def palette/read () (palette/current))
```

After loading the file, try `(set-unsafe palette/current (fn () 'green))`
at the REPL. Now `(palette/read)` returns `green`. Even the library's own
calls look up the current shared definition.

The declaration applies from that point through later blocks in this load.
Use one symbol without a slash. Direct top-level `set`, `set-unsafe`, `def`
and `mac` share names starting with the declared prefix and a slash. Other
symbol targets become local, even when a global has the same name. Write
the full exported name wherever you use it. Each load starts with its own
scope and namespace choice. Nested expressions and macro expansions follow
ordinary Bel assignment rules, so this convention does not isolate effects.

### Document-local bindings

At the top level, use `set-local` for one value and `def-local` for a
function. Each binding is visible from its declaration through later
blocks in the same document. A local shadows a global with the same name.
A second assignment updates the binding that earlier functions captured.

```rbel example=local-amount
(set-local minutes 30)
=> 30
```

```rbel example=local-function
(def-local duration () minutes)
(duration)
=> 30
```

Each load starts a fresh local scope. A function you share with `def`
keeps access to its document’s locals after the load returns. The caller
can use that function without importing its private names. Use `let` for
a binding inside an expression.

### Shared global assignments

Loaded files share global bindings. The first assignment records the binding's owner. If another file assigns to the same global through `set`, `def`, or `mac`, RBel writes a warning to stderr and uses the new value. The assignment also succeeds when stderr is unavailable. The original file stays the owner, and assignments from that file remain quiet when it is reloaded.

Assignments to lexical and dynamic bindings are quiet. A write in a function uses the source containing the assignment. A macro's generated form uses the invocation site, while an original source form passed through the expansion keeps its own site. A generated function retains the site that supplied its body.

Interactive submissions and code without a file site have an unknown source. An anonymous write warns when the owner is a known file. A file write over an anonymous owner also warns and keeps the unknown owner. Two anonymous writes are quiet. A warning includes a line number when the source form records one.

A relative load in anonymous code starts from the active document, or from the working directory in an interactive session or command with no active document. A generated load uses its macro invocation's site when the site is available.

Use `set-unsafe` for a deliberate override. It accepts the same assignments as `set` and suppresses the warnings from its own writes. Assignments performed while evaluating its values still follow the ordinary rules. Direct pair mutations, including reference helpers such as `zap` and `push`, can bypass named assignment diagnostics.

`rbel/warn` renders a message as Bel's `prnice` would, then writes the characters and a newline to stderr as UTF-8. Bel's bit-stream printing operations use the installed `chars` table.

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

### Recorded output

The REPL records program output in `rbel stdout` and `rbel stderr` fences.
Loading or checking a document ignores their bodies. They record a previous
run; they do not supply executable forms or output expectations.

An example can resume after output blocks with its `=>` or `~=>` expectation
in the reopened example fence. Only fence boundaries and whitespace may
separate those blocks. Prose or another active block ends that association.
The expression runs once when checked, and its return value is compared with
the expectation. See the [REPL](repl.rbel.md#frame-program-output) for output
framing and transcript behavior.

### Pending directive

Any block with a `pending` directive will never evaluate. It's similar to commenting out a block of code.

## File conventions

Uppercased filenames mean "this is a conventional file that can be read by other tools. "`MAIN.rbel.md` is the primary RBel entry point for the directory that contains it. When a directory is explicitly selected as an RBel entry point, its immediate `MAIN.rbel.md` file will be the file that is evaluated first.
