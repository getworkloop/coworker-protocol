# The RBel language

By Randall Bennett · November 29, 2026

RBel lets people, AI and software read the same document to understand
a program. The prose explains why a rule matters. The code implements
it. Examples show what should happen when someone changes an input.

Try `(* 2/3 2/3)` in the RBel REPL. The first item names the operation,
so this multiplies two fractions. The answer should be exactly `4/9`.
The implementation can change how it stores the numbers as long as it
preserves that result.

RBel builds on Paul Graham’s [Bel](bel.rbel.md). It uses Lisp’s
parenthesized calls and defines its own vocabulary. The `bel/` prefix
lets you call a Bel operation directly when RBel uses the same name
for something else.

Donald Knuth’s literate programming inspired the format. I first
encountered the idea through literate CoffeeScript. Graham published
Bel with a guide to its source and separated the formal definition
from the question of how to run it efficiently.

```rbel code
(namespace nil)
(require "bel.rbel.md")
```

I started with Coworker Protocol. I wanted a way to say exactly what
coworkers could count on while giving them room to choose how to do
the work. Bel’s treatment of numbers gave me an example.

In the first expression below, the two lists of `t` values in the real
part represent the numerator and denominator of `2/3`. The imaginary
part is zero. The last two expressions show imaginary numbers instead.
These examples are marked `pending`, so the runner skips them.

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

In a program we can write `2/3`, `3`, `+i` and `+2i` directly.
The next two pending examples show the arithmetic a reader should
expect from the shorter notation.

```rbel example=bel-arithmetic pending
(* 2/3 2/3)
=> 4/9

(+ 0.1 0.2)
=> 0.3
```

While I was writing this explanation, GPT 6.2 Astra was working on
how quickly RBel could run `(nof 10 (rand 10))`. That division of
work matters to me. We can check what an expression promises while
someone else works on making it faster.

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

### Pack-local document bindings

A local document declares its own names before requiring them. This
consumer names the [Workloop pack](../../resources/packs/workloop/pack.rbel.md).
The UUID identifies the logical dependency. The host selects the file.
A trusted installation snapshot can pin the selected contents separately.

```rbel code pending
(bind-resources '((~workloop cwp://01a2ca19-6c15-76ca-8c6b-7950fc7061ec)))
(require "~workloop")
```

From the consumer checkout, point `WORKLOOP_RBEL_SOURCE` at a trusted
protocol checkout. For a consumer in `team/pack.rbel.md`, supply
the file under the declared logical ID.

```sh
rbel="$WORKLOOP_RBEL_SOURCE/coworkers/bin/rbel"
pack="$WORKLOOP_RBEL_SOURCE/resources/packs/workloop/pack.rbel.md"
id=cwp://01a2ca19-6c15-76ca-8c6b-7950fc7061ec
"$rbel" --resource "$id" "$pack" team/pack.rbel.md
```

To try a local edit, add an override for that consumer. Omit the
override on the next run to use the original mapping again.

```sh
"$rbel" --resource "$id" "$pack" \
  --override team/pack.rbel.md '~workloop' "$edited_pack" test --dir team
```

The native CLI accepts repeated options before a file, `--eval-with`
or `test`. Paths resolve from the working directory. A declaration
pairs an alias with a resource symbol. Only the declaring file sees the
alias. An override for that canonical file and alias wins over the
resource map. An undeclared alias or an unmapped ID fails on use.
Built-in names are reserved. Local aliases use ASCII letters, digits,
hyphens and underscores after `~`.

IDs are opaque to the loader. The caller verifies content and supplies
existing local files. No directory search or remote lookup occurs.
Relative imports stay under the importing file’s directory and `~@/`
still selects the host root. Canonical file paths determine `require`
identity. Exported RBel namespaces still share the interpreter.

### Relative loads

Resolve other relative loads from the file containing the load. Anonymous code
uses the active document, or the working directory when there is no active
document. On the local filesystem, when the bare name `rbel.rbel.md` has no local file, use the bundled
copy and its bundled dependencies. Explicit loads can still replace existing
definitions and follow the shared assignment rules below.

## The syntax

An RBel document combines Markdown prose and fenced blocks. The prose
explains the decisions a maintainer needs to preserve. Directives on
the opening fence tell the interpreter how to handle the contents.

The first fence below has no directives. The next three show how
`pending` disables a string, a piece of code and an example.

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

When RBel evaluates a form, it decides whether to display the result.
An example can supply an expectation. If the result disagrees, the
diagnostic shows both values.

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

### Directives

| Directive | Purpose |
| --- | --- |
| `id=$SLUG` | Give the block a stable name. |
| `bind=$VARNAME` | Bind its value in the current file or REPL scope. |
| `type=prose` | Explain a decision in plain text. |
| `type=string` | Make text available as a string. |
| `type=code` | Evaluate the forms in order. |
| `example` | Run an illustration in example mode, optionally checking a result. |
| `pending` | Skip this block. |

### Prose blocks

Use ordinary Markdown to explain why the code works this way and
what another implementation must preserve. The interpreter skips
that explanation. The next fence shows the explicit prose form.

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

The local rule applies to direct top-level `set`, `rbel/set-unsafe`, `define-component`, `define-function`,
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

Run examples to check the behavior a document describes. Ordinary
loads skip them. The snippets here are marked `pending` to illustrate
the syntax without running the forms.

```rbel type=code example pending
(prn "Running checks...")
```

Use `=>` when the result should equal the value on the next line.

```rbel type=code example pending
(+ 1 1)
=> 2
```

Use `~=>` when the result should differ from the value shown.

```rbel type=code example pending
(+ 1/10 1/5)
~=> 0.30000000000000004
```

This pending example sketches an expected error for division by zero.

```rbel type=code example pending
(/ 1 0)
err> "Error: Cannot divide by zero."
```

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
(set bel/fn fn)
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
call site. Use `bel/def`, `bel/fn` and `bel/mac` for the original spellings.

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

### Read the host clock

Use `(rbel/now)` to record an instant as an integer count of milliseconds
since the Unix epoch. The host must grant the `now` capability. It receives
`"milliseconds"` and returns decimal text, so a test host can supply a fixed
instant. Time zones only matter when displaying that instant. The wall
clock can move backwards.

```rbel code
(define-function rbel/now ()
  (rbel/integer/from-text (rbel/capability "now" "milliseconds")))
```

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

### Namespace references and inequality

In RBel files and at the prompt, a leading `~` belongs to the symbol.
Quote a reference to keep it as data. Reading it does not resolve a name
or load a document. A string such as `"~cwp"` remains text.

```rbel example=namespace-symbols
(map '(~task ~planning/task ~@/types/task) symbol-to-text)
=> ("~task" "~planning/task" "~@/types/task")

(second '(ref ~coworker))
=> ~coworker
```

Use `not` to negate a predicate call, as in `(not (completed? task))`.
When passing a negated function to another function, use
`(compose not completed?)`. Bel sources (`.bel` and the embedded Bel
implementation) retain their `~` shorthand.

Use `=` for equality and `!=` for inequality. The latter negates the
result of comparing all the arguments with `=`, including nested lists.
Only the complete token `!=` means inequality. A leading `!` does not
negate a predicate.

```rbel code
(define-function != args (not (apply = args)))
```

```rbel example=structural-inequality
(!= '(ref ~task) (list 'ref '~task))
=> nil

(apply != '(open done))
=> t

(first '(!= status (constant done)))
=> !=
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

### Render a component

The [reader](repl-reader.rbel.md#read-a-component) expands tags into
ordinary `render` forms. The macro captures a zero-argument function in
a tagged pair. Calling `render/tree` on that value evaluates the component
and configuration in the author's lexical scope. A missing configuration
supplies the empty record. Each positional child has its own delayed
expression. A mapped list remains a list and a string remains text.

A function component receives the record and, when present, an ordered
list of delayed children. Treat the list as immutable. Return the children
you want to display, in any order, directly or inside another component.
A symbol produces a data tree with its configuration and realized children.
A conditional returning `nil` keeps its position. Reusing a delayed value
runs its expression on each visit, so keep rendering free of writes.

```rbel code
(define-function render/tree (value)
  (if (or (not (list? value)) (string? value)) value
      (or (number? value) (function? value)) value
      (and (identical? (first value) 'renderable)
           (= (length value) 2) (function? (second value))) ((second value))
      (map value render/tree)))

(define-function render/build (component config children)
  (if (not (record? config)) (error 'invalid-component-configuration)
      (function? component)
      (render/tree (if children (component config children) (component config)))
      (symbol? component) (list component config (map children render/tree))
      (error 'invalid-component)))

(define-macro render (component config . children)
  (let delayed (map children
                 (function (child)
                   `(list 'renderable (function () (render/tree ,child)))))
    `(list 'renderable
           (function () (render/build ,component ,config (list ,@delayed))))))
```

### Load the standard library

The [standard library](stdlib.rbel.md) supplies `record/get` and the other
qualified operations used below.

```rbel code
(require "stdlib.rbel.md")
```

### Declare a mounted component

[Component declarations](component.rbel.md) bind inputs from a record
and separate local state initialization from rendering. A declaration
has the same document scope as a function.

```rbel code
(require "component.rbel.md")
(set define-component component/define-component)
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
