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
(namespace nil)
(require "bel.rbel.md")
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

Every run starts with Bel, RBel, and the standard library available. The standard
library exports names such as `std/io/read-text` and `record/get`. Documents, stdin, CLI expressions,
and interactive sessions share this environment without a setup block or
`!load` directive. Startup installs definitions without opening external
resources.

Use `(require "~cwp")` to load the protocol once per interpreter. Use
`(bel/load "~cwp")` to evaluate it again. Both return `nil` on success,
including when `require` skips a document. RBel leaves bare `load` unbound.

Each evaluation runs forms in order with a fresh local scope and access
to shared definitions. A plain `.bel` file supplies forms directly. An
`.rbel.md` file supplies its active code blocks. Ordinary loads skip examples
and pending blocks.

`(rbel/loader/loaded? "~cwp")` returns `t` after a successful load and
`nil` before it. All three operations use the same resolved document identity.
Invalid references and cycles raise errors. A failed first load can be
retried even if it left some definitions behind. A failed reload preserves
the record of an earlier successful load.

`(require "~@/shared.bel")` reads `shared.bel` from the root declared by the
host, even in a nested document. The browser host supplies a set of files.
The CLI uses the working directory, or the entry file's directory if the
entry file is outside it. Use a file name or a child path for loads relative to the current document.
A `..` component is invalid anywhere in a load, including after `~@/`.
For a file in another branch, start at `~@/` and name the path from there.

The host also supplies **bindings**, names for resources. Both the CLI
and browser bind `~rbel` to the language document, `~cwp` to the protocol
and `~cwr` to the runtime with its software adapter. A pack can use
`(require "~cwp")` without knowing where the host stores the protocol.
Each document resolves its relative dependencies beside its own source.

A directory binding resolves children. For example,
`(require "~adapters/software.rbel.md")` selects the bundled software
adapter. The directory itself cannot be evaluated. Unknown bindings
fail without searching the host root.

Resolve other relative loads from the file containing the load. Anonymous code
uses the active document, or the working directory when there is no active
document. On the local filesystem, when the bare name `rbel.rbel.md` has no local file, use the bundled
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
`bind=$VARNAME` - Bind the block value to `$VARNAME` in the current file or REPL scope.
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

A string block preserves indentation and the newline before the closing
fence. An empty body binds `nil`, Bel's empty string. `type=string` and
`string` select the same block kind.

Use `{{expression}}` to insert a string from the document's current scope.
RBel evaluates expressions from left to right when the block runs. Each
must return a string. Write `\{{` for literal opening braces. RBel never
evaluates markers in the inserted text.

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
`pending` neither execute nor bind a value. Bindings use the same scope and
assignment rules as `set`, described below.

In the REPL, a string block or a code block with `bind=` waits for its closing
fence. This lets several submissions supply one block. Saving an open block
preserves the submitted text. A saved file uses file scope when reloaded. Ordinary code blocks still execute on each submission.

### Host services

Use `rbel/deadline` to limit a [subprocess read](subprocess.rbel.md#host-io-for-requests).
`rbel/getenv` reads an environment variable. `rbel/temp-directory` creates
a private directory that the evaluator removes when it exits.

```rbel code
(def rbel/deadline (seconds)
  (rbel/subprocess (list 'deadline seconds)))

(def rbel/getenv (name)
  (rbel/subprocess (list 'getenv name)))

(def rbel/temp-directory ()
  (rbel/subprocess '(temp-directory)))
```

### Choosing what a document shares

A new top-level name stays in the file by default. Two libraries can each
define `color` without changing one another. Each load starts fresh. A
nested load chooses its own namespace and restores the caller's scope on
return or error. Blocks in one file share that scope.

To publish selected bindings, put a single namespace declaration first.
Save this example as `palette.bel`.

```rbel code pending
(namespace palette)
(set color 'blue)
(define-function current () color)
(define-function read-color () (current))
(export current)
(export read-color)
```

The caller can replace an export while the library keeps its helpers
private. Try these expressions in the REPL.

```rbel example pending
(require "palette.bel")
=> nil
(palette/read-color)
=> blue
(rbel/set-unsafe palette/current (fn () 'green))
(palette/read-color)
=> green
```

An export shares the live binding. A write to `current` inside the file
also changes `palette/current`. Export each name after defining it. Use a
single symbol for the namespace. Slashes separate nonempty parts, so
`(namespace team/workers)` exports `role` as `team/workers/role`.

Use `(namespace nil)` as the first form to define names directly in the
global environment. This file uses it for the [default vocabulary](#default-vocabulary).
Libraries use a named namespace and export the names they share. The REPL starts in global scope
so definitions remain available across submissions.

The local rule applies to direct top-level `set`, `rbel/set-unsafe`, `define-function`,
`define-macro`, `def`, `mac` and named block bindings. Functions capture earlier locals and can
refer to themselves recursively. Nested assignments use Bel's usual
lookup rules. Use `let` for a binding within one expression.

### Shared global assignments

Files can read and replace shared bindings. The first assignment records the binding's owner. If another file assigns to the same global through `set`, `define-function`, `define-macro`, `def`, or `mac`, RBel writes a warning to stderr and uses the new value. The assignment also succeeds when stderr is unavailable. The original file stays the owner, and assignments from that file remain quiet when it is reloaded.

Assignments to lexical and dynamic bindings are quiet. A write in a function uses the source containing the assignment. A macro's generated form uses the invocation site, while an original source form passed through the expansion keeps its own site. A generated function retains the site that supplied its body.

Interactive submissions and code without a file site have an unknown source. An anonymous write warns when the owner is a known file. A file write over an anonymous owner also warns and keeps the unknown owner. Two anonymous writes are quiet. A warning includes a line number when the source form records one.

A relative load in anonymous code starts from the active document, or from the working directory in an interactive session or command with no active document. A generated load uses its macro invocation's site when the site is available.

Use `rbel/set-unsafe` for a deliberate override. It accepts the same assignments as `set` and suppresses the warnings from its own writes. Assignments performed while evaluating its values still follow the ordinary rules. Direct pair mutations, including reference helpers such as `zap` and `push`, can bypass named assignment diagnostics.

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

## Default vocabulary

RBel defines its unqualified list operations, record predicate, and
pipeline here. Libraries publish additional names under their own prefixes.

### Call Bel forms

Bel forms such as `if` control which arguments run. These macros pass the
expressions to the original forms so that only the selected branch runs.

```rbel code
(mac bel/if args (bel/cons 'if args))
(mac bel/quote args (bel/cons 'quote args))
(mac bel/fn args (bel/cons 'fn args))
(mac bel/where args (bel/cons 'where args))
(mac bel/dyn args (bel/cons 'dyn args))
(mac bel/after args (bel/cons 'after args))
(mac bel/ccc args (bel/cons 'ccc args))
(mac bel/thread args (bel/cons 'thread args))
```

```rbel example=bel-forms
(bel/if t (bel/quote ready) (err 'unused))
=> ready

((bel/fn (x) (bel/car x)) '(a b))
=> a
```

### Define functions and macros

Use `define-function` to name a function and `function` to create an anonymous
one. A macro receives unevaluated arguments and returns code to run at the
call site. The short forms `def`, `fn` and `mac` remain available.

```rbel code
(set define-function bel/def)
(set define-macro bel/mac)
(set function bel/fn)
```

```rbel example=definitions
(do (define-function double (x) (* x 2))
    (map '(1 2 3) (function (x) (double x))))
=> (2 4 6)

(do (define-macro twice (expr) `(do ,expr ,expr))
    (let count 0 (twice (set count (+ count 1)))))
=> 2
```

Code that previously called `(function value)` to test a value should use
`(function? value)` for a boolean or `(bel/function value)` for the Bel tag.

### Reduce a list

`(reduce items combine)` combines items from the right, preserving
the behavior of `(bel/reduce combine items)`. A singleton returns its item.
An empty list returns `nil`.

```rbel code
(define-function reduce (items combine) (bel/reduce combine items))
```

```rbel example=reduce-items
(reduce '(1 2 3) -)
=> 2

(reduce '(7) +)
=> 7

(reduce nil +)
=> nil

(bel/reduce - '(1 2 3))
=> 2
```

### Bind several names

Each value in `with` can use the names bound earlier. For the original Bel
behavior use `bel/with`, where all values use the surrounding scope.
Migrate old `with` calls to `bel/with` before changing `withs` to `with`.

```rbel code
(set with bel/withs)
```

```rbel example=binding-scope
(let x 1 (with (x 10 y (+ x 5)) (list x y)))
=> (10 15)

(let x 1 (bel/with (x 10 y (+ x 5)) (list x y)))
=> (10 6)
```

### Optional arguments and identity

Use `optional` in a parameter list. Its default runs only when the argument is omitted.
`identical?` tests Bel identity. Use `=` to compare contents. Raise an error with `error`.

```rbel code
(set error bel/err)
(set identical? bel/id)
(set optional bel/o)
```

```rbel example=optional-identity
((function (x (optional y (+ x 1))) y) 4)
=> 5

((function ((optional x (error 'unused))) x) nil)
=> nil

(let x (list 1) (list (identical? x x) (identical? x (list 1))))
=> (t nil)

(try e (error 'missing) e 'unexpected)
=> missing
```

### Handle an error

`(try name expression on-error on-success)` evaluates the expression once.
If it raises an error, the first branch runs with `name` bound to the error.
Otherwise the second branch runs with `name` bound to the result, even
when the result is `nil`. Only the selected branch runs. An error raised
inside that branch passes to the enclosing handler.

```rbel code
(set try bel/eif)
```

```rbel example=try-result
(try result (+ 2 3) (list 'error result) (list 'ok result))
=> (ok 5)

(try result (error 'missing) (list 'error result) (list 'ok result))
=> (error missing)
```

### Negate a value

Only `nil` is false. Zero and nonempty lists are true.

```rbel code
(set not bel/no)
```

```rbel example=negation
(map '(nil t 0 (a)) not)
=> (t nil nil nil)
```

### Test strings and symbols

`string?` recognizes lists of characters. `symbol?` recognizes symbols.
Both accept `nil`, which represents the empty string and is also a symbol.
Use `(and name (symbol? name))` when a name is required.

```rbel code
(set string? bel/string)
(set symbol? bel/symbol)
```

```rbel example=text-predicates
(list (string? "hi") (symbol? "hi") (string? 'hi) (symbol? 'hi))
=> (t nil nil t)

(list (string? nil) (symbol? nil))
=> (t t)
```

### Recognize characters, pairs and lists

A nonempty list is a pair. A dotted pair is a list only when its tail is
a list. The empty list is not a pair. A string is a list of characters.

```rbel code
(set character? bel/char)
(set pair? bel/pair)
(set list? bel/proper)
```

```rbel example=list-shapes
(list (character? \a) (pair? '(a . b)) (list? '(a . b)) (pair? nil) (list? nil))
=> (t t nil nil t)
```

### Recognize numbers

Use `integer?` for signed integers and `nonnegative-integer?` when zero
and positive integers are valid. Both accept compact integers.

```rbel code
(set number? bel/number)
(set real? bel/real)
(set integer? bel/int)
(set nonnegative-integer? bel/whole)
```

```rbel example=numeric-predicates
(list (number? 1/2) (real? 1/2) (integer? 1/2) (integer? -1) (nonnegative-integer? 0))
=> (t t nil t t)
```

### Test functions and parity

`function?` returns `t` for primitives and closures. Use `bel/function`
when you need the specific kind, `prim` or `clo`. The parity predicates
accept negative integers and return `nil` for nonintegral fractions.

```rbel code
(def function? (value) (if (bel/function value) t nil))
(set even? bel/even)
(set odd? bel/odd)
```

```rbel example=function-parity
(list (function? bel/car) (function? 'name) (even? 0) (odd? -3) (odd? 1/2))
=> (t nil t t nil)
```

### Convert between symbols and text

A symbol's name can include spaces. The name of `nil` is the text
`"nil"`. Empty text produces a symbol with an empty name.

```rbel code
(set text-to-symbol bel/sym)
(set symbol-to-text bel/nom)
```

```rbel example=symbol-text
(list (symbol-to-text 'hello) (symbol-to-text (text-to-symbol "a b")) (text-to-symbol "nil"))
=> ("hello" "a b" nil)
```

### Convert values to text

`to-text` returns the text that `bel/prs` produces. It joins the values
without adding spaces or writing to a stream. With no arguments or a
single `nil`, it returns the empty string, represented by `nil`.

```rbel code
(set to-text bel/prs)
```

```rbel example=to-text
(to-text "items " '(a b) " count " 2)
=> "items (a b) count 2"
```

### Work with lists

`first`, `second`, and `third` each return one item, or `nil` if the list
is too short. `take` returns a list, even when you ask for one item.

```rbel code
(def first (items) (bel/car items))
(def rest (items) (bel/cdr items))
(def second (items) (first (rest items)))
(def third (items) (first (rest (rest items))))
(def length (items) (bel/len items))
(def take (items count) (bel/first count items))
(def sort (items before) (bel/sort before items))
(def find (items predicate) (bel/find predicate items))
(def nth (items index) (bel/nth index items))
(def drop (items count) (bel/drop count items))
(def reverse (items) (bel/rev items))
(def duplicates (items) (bel/dups items))
(def starts-with? (items prefix) (bel/begins items prefix))
(def contains? (items item) (if (bel/mem item items) t nil))
(def all? (items predicate) (bel/all predicate items))
(def remove (items item) (bel/rem item items))
(def any? (items predicate) (if (bel/some predicate items) t nil))
(def filter (items predicate) (bel/keep predicate items))
(def map (items transform) (bel/map transform items))
```

Use `(sort items before)` with a strict comparison. Tied items keep their
input order. Use `bel/sort` for callbacks that expect the comparison first.

```rbel example=sort-items
(sort '(3 1 2) <)
=> (1 2 3)
```

Use `(find items predicate)` to return the first matching item or `nil`.
The predicate runs in order and stops at the first match.

```rbel example=find-item
(list (find '(a (b) (c)) pair?) (find '(a b) pair?))
=> ((b) nil)
```

`nth` counts from one. A position outside the list raises `mistype`.
Use `(bel/nth index items)` when a callback expects the index first.

```rbel example=list-index
(list (nth '(a b c) 2) (bel/nth 2 '(a b c)) (2 '(a b c)))
=> (b b b)

(let xs (list 'a 'b) (do (set (nth xs 2) 'z) xs))
=> (a z)
```

`duplicates` returns each repeated value once, in order of first appearance.
`starts-with?` accepts lists or strings. An empty prefix always matches.
For a custom comparison, use `bel/dups` or `bel/begins`.

```rbel example=list-duplicates-and-prefixes
(duplicates '(a b b a a c))
=> (a b)

(list (starts-with? "hello" "he") (starts-with? '(a) '(a b)) (starts-with? nil nil))
=> (t nil t)
```

`all?` stops at the first failed test and returns `t` for an empty list.
`remove` drops every equal item and preserves the order of the rest.
Use `(bel/rem item items compare)` for a custom comparison.

```rbel example=all-and-remove
(list (all? '(1 3) odd) (all? '(1 2) odd) (all? nil odd))
=> (t nil t)

(remove '(a b a c) 'a)
=> (b c)
```

Use `contains?` to test for an equal item and `any?` to test a predicate.
Both return `t` or `nil` and stop at the first match. Use `bel/mem` or
`bel/some` when you need the matching suffix itself.

```rbel example=list-predicates
(list (contains? '(a b c) 'b) (contains? '((a) (b)) (list 'b)) (contains? nil 'a))
=> (t t nil)

(list (any? '(2 3 4) odd) (any? '(2 4) odd) (any? nil odd))
=> (t nil nil)

(let xs '(a b c)
  (list (id (bel/mem 'b xs) (rest xs))
        (id (bel/some (fn (item) (id item 'b)) xs) (rest xs))))
=> (t t)
```

Drop a whole number of items to get the original suffix. Reversing a list
returns its items in the opposite order.

```rbel example=list-suffix
(let xs '(a b c) (list (drop xs 2) (id (drop xs 0) xs) (id (drop xs 2) (bel/cddr xs))))
=> ((c) t t)

(list (drop '(a) 3) (reverse '(a b c)) (reverse nil))
=> (nil (c b a) nil)
```

```rbel example=list-first
(first '(monday-9 tuesday-10))
=> monday-9

(second '(monday-9 tuesday-10 wednesday-11))
=> tuesday-10

(third '(monday-9 tuesday-10 wednesday-11))
=> wednesday-11

(list (second nil) (second '(a)) (third nil) (third '(a)) (third '(a b)))
=> (nil nil nil nil nil)

(map '((a b) (c d)) second)
=> (b d)

(take '(monday-9 tuesday-10) 1)
=> (monday-9)

(rest '(monday-9 tuesday-10))
=> (tuesday-10)

(length '(monday-9 tuesday-10))
=> 2

(first nil)
=> nil

(list (map nil first) (filter nil first) (take nil 3))
=> (nil nil nil)
```

Use the `bel/` prefix to call the underlying Bel operations with their
original argument order. For example, `bel/first` takes the count first.

```rbel example=bel-list-operations
(bel/first 2 '(a b c))
=> (a b)

(bel/map bel/car '((a b) (c d)))
=> (a c)

(bel/map bel/cons '(a b) '(1 2))
=> ((a . 1) (b . 2))
```

### Add an item to the front

`prepend` returns a new list with one item before the original items.
A list passed as the item stays together. Use `bel/cons` to build a dotted pair.

```rbel code
(def prepend (items item) (bel/join item items))
```

```rbel example=prepend
(let later '(tuesday wednesday)
  (list (prepend later 'monday) later))
=> ((monday tuesday wednesday) (tuesday wednesday))

(prepend nil '(monday 9))
=> ((monday 9))
```

### Compare lists as sets

A coworker can qualify through several teams and still need only one
invitation. These operations compare items with Bel's `=`, so two lists
with equal contents count as the same item. Results keep the first
occurrence of each item, reading the left list before the right.

`unique` removes repeats. `union` includes everyone on either list.

```rbel code
(def unique (items) (bel/dedup items))
(def union (left right) (unique (bel/append left right)))
```

```rbel example=unique
(unique '(dan alice dan))
=> (dan alice)

(unique '((dan sales) (dan support) (dan sales)))
=> ((dan sales) (dan support))

(unique nil)
=> nil
```

```rbel example=union
(union '(dan alice dan) '(alice sam sam))
=> (dan alice sam)

(union nil '(sam sam))
=> (sam)
```

`intersection` keeps everyone on both lists. `difference` keeps only
those on the first list who are absent from the second.

```rbel code
(def intersection (left right)
  (filter (unique left) (fn (item) (bel/mem item right))))

(def difference (left right)
  (filter (unique left) (fn (item) (not (bel/mem item right)))))
```

```rbel example=intersection
(intersection '(dan alice dan sam) '(sam dan dan))
=> (dan sam)

(intersection '(dan) nil)
=> nil
```

```rbel example=difference
(difference '(dan alice dan sam) '(alice))
=> (dan sam)

(difference '(dan dan) nil)
=> (dan)
```

Use `subset?` to ask whether everyone invited is eligible. An empty
invitation list always satisfies that rule.

```rbel code
(def subset? (items candidates)
  (bel/all (fn (item) (bel/mem item candidates)) items))
```

```rbel example=subset
(subset? '(alice dan alice) '(dan alice sam))
=> t

(subset? '(dan sam) '(dan))
=> nil

(subset? nil nil)
=> t
```

### Recognize a record

`record?` checks whether a value is a list of two-item entries with distinct
keys. The [record library](stdlib/record.rbel.md) creates and updates records.

```rbel code
(def record? (value)
  (and (list? value)
       (all? value (fn (entry) (and (list? entry) (= 2 (length entry)))))
       (not (duplicates (map value first)))))
```

```rbel example=record-shape
(record? '((minutes 30)))
=> t

(record? '((minutes 30) (minutes 45)))
=> nil

(record? '((minutes)))
=> nil
```

### Load the standard library

The [standard library](stdlib.rbel.md) supplies `record/get` and the other
qualified operations used below.

```rbel code
(require "stdlib.rbel.md")
```

### Pass a result to the next call

`pipeline` passes the starting value as the first argument of the first call.
Each following call receives the previous result in the same position.
For example, the first step below selects a meeting and the second
reads its duration.

RBel expands the pipeline into ordinary nested calls before evaluation.
The example expands to `(record/get (first '(((minutes 30)) ((minutes 60)))) 'minutes)`.

```rbel code
(mac pipeline (initial . steps)
  (foldl (fn (step previous)
           (if (and (pair? step) (list? step))
               (prepend (prepend (rest step) previous) (first step))
               (err 'invalid-pipeline-step)))
         initial steps))
```

```rbel example=pipeline
(pipeline '(((minutes 30)) ((minutes 60)))
  (first)
  (record/get 'minutes))
=> 30
```

With no steps, the starting value passes through unchanged. Each step
must be a nonempty call. A step can take several additional arguments.

```rbel example=pipeline-steps
(pipeline '(1 2 3 4 5) (filter odd) (take 2) (map (fn (x) (* x 10))))
=> (10 30)

(pipeline 42)
=> 42

(pipeline nil (record/with 'minutes 30 'room 'office) (record/get 'room))
=> office

(let count 0
  (let result (pipeline (do (set count (+ count 1)) 5) (- 2) (* 4))
    (list result count)))
=> (12 1)

(safe (pipeline 1 ()))
=> nil
```

To find who still needs an invitation, start with qualified coworkers,
keep those available, then remove those already invited.

```rbel example=pipeline-invitations
(bel/with (qualified '(dan alice dan sam)
       available '(sam dan)
       invited '(sam))
  (pipeline qualified
    (intersection available)
    (difference invited)))
=> (dan)
```

## File conventions

Some tools use `MAIN.rbel.md` as a conventional filename. A load names
the document explicitly, as in `(require "office/MAIN.rbel.md")`.

### Explicit Bel operations

Use the `bel/` prefix for specialized operations, including `bel/whilet`.
These names remain accessible through the Bel namespace.

```rbel example=qualified-loop
(let items '(a b) (let result nil (do (bel/whilet item (bel/pop items) (set result (prepend result item))) result)))
=> (b a)

(get 'whilet globe identical?)
=> nil
```
