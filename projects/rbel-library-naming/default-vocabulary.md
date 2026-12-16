# Which Bel names belong in RBel?

Keep 45 shared names, give 30 operations an RBel spelling or calling convention,
and require `bel/` for the other 251. This is a proposal. The original proposal covered 326 shared names. The
[global inventory](global-inventory.md) now has 321.

The proposal would leave **91 unqualified globals**. That includes 45
shared names, the 16 original RBel definitions, `fn`,
and 29 distinct replacements because `cddr` and `drop` share one operation.

`second` and `third` are now available. The original scan found 217 matches
for `cadr` and `caddr` in application code. [CWP declarations](../../areas/cwp/declarations.rbel.md)
now uses `(get (second entry) actions)`. The original operations now require
`bel/cadr` and `bel/caddr`.

| Recommendation | Names | Names seen in code | Matches |
| --- | ---: | ---: | ---: |
| Keep the current meaning | 45 | 36 | 4,635 |
| Give RBel its own operation | 30 | 22 | 786 |
| Require the Bel prefix | 251 | 25 | 249 |

The pre-migration scan covers 135 application documents in the vocabulary worktree. It
counts symbols immediately after an opening parenthesis in active code fences.
It excludes the interpreter, bootstrap, performance project, planner, results
directories, and examples. It counts some data and parameters, including
`(parameters nil)` and `(o reason)`. It misses callbacks, shorthand and
generated code. For example, `odd` in `(filter xs odd)` would be missed.
Use the counts to prioritize review. A zero alone cannot
justify removing a binding.

## Keep 45 names

Keep names that read naturally in ordinary expressions, support the language's
binding conventions, or already have an explicit RBel contract. These names
account for 82% of matches. Keep the original argument order and results.

**Definitions and bindings**

```text
def let require set set-unsafe with withs
```

**Control and iteration**

```text
and case do each iflet or repeat t unless when whenlet while o
```

**Functions and errors**

```text
apply compose err safe
```

**Numbers and comparison**

```text
* + - / < <= = > >= abs ceil floor id max min mod round
```

**Collections and values**

```text
append last list type
```

`o` marks an optional parameter and `t` is the truth value. Preserve the
distinction between `id` and `=`. Two separately constructed lists can have
equal contents without sharing identity. Keep `set-unsafe` as agreed in the
[naming intent](INTENT.md). Keep `safe` for expressions where returning
`nil` on error is intentional.

## Give 30 operations an RBel interface

The table records the original proposal. RBel now uses `(drop items count)`
and `(reverse items)`. For predicates, use `(contains? items item)` and
`(any? items predicate)`. The original Bel functions still return suffixes.
Use `(all? items predicate)` to test every element and `(remove items item)`
to omit all equal values. Use `bel/rem` with a custom comparison.
Use `(duplicates items)` and `(starts-with? items prefix)` for default equality.
Keep `bel/dups` and `bel/begins` for custom comparisons. Use `(nth items index)` for
one-based indexing and `(bel/nth index items)` for index-first calls.
RBel takes the list first in `find` and `sort`. Bel takes the function first.

| Current name | Proposed RBel | Files | Matches |
| --- | --- | ---: | ---: |
| `cddr` | `drop` | 6 | 22 |
| `rev` | `reverse` | 13 | 23 |
| `drop` | `drop` | 1 | 2 |
| `nth` | `nth` | 0 | 0 |
| `rem` | `remove` | 1 | 1 |
| `mem` | `contains?` | 23 | 84 |
| `some` | `any?` | 7 | 12 |
| `all` | `all?` | 10 | 59 |
| `find` | `find` | 4 | 10 |
| `sort` | `sort` | 1 | 3 |
| `begins` | `starts-with?` | 1 | 1 |
| `dups` | `duplicates` | 3 | 14 |
| `no` | `not` | 66 | 321 |
| `string` | `string?` | 19 | 37 |
| `symbol` | `symbol?` | 6 | 31 |
| `char` | `character?` | 0 | 0 |
| `number` | `number?` | 0 | 0 |
| `real` | `real?` | 0 | 0 |
| `int` | `integer?` | 6 | 9 |
| `whole` | `nonnegative-integer?` | 1 | 1 |
| `pair` | `pair?` | 8 | 24 |
| `proper` | `list?` | 7 | 40 |
| `function` | `function?` | 0 | 0 |
| `sym` | `text-to-symbol` | 4 | 4 |
| `nom` | `symbol-to-text` | 5 | 22 |
| `prs` | `to-text` | 24 | 56 |
| `eif` | `try` | 9 | 10 |
| `mac` | `define-macro` | 0 | 0 |
| `even` | `even?` | 0 | 0 |
| `odd` | `odd?` | 0 | 0 |

### List access and order

- `(second xs)` uses `(first (rest xs))` and `(third xs)` uses
  `(first (rest (rest xs)))`. Both return `nil` for missing positions
  in proper lists. For dotted pairs, keep explicit Bel operations.
- Use `(drop xs 2)` for proper lists and `(reverse xs)` to reverse them.
  Use `bel/drop` for count-first callbacks. Keep `nth` one-based.
- Use `(find items predicate)` for the first matching item or `nil`.
  Keep `bel/find` for predicate-first callbacks.
- Use `(sort items before)` with a strict comparator to preserve tie order.
- For `remove`, and `starts-with?`, put the collection first.
  Preserve comparison behavior, evaluation order for expressions with effects,
  and the order of results. `duplicates` should report each repeated item once.

### Predicates and values

Use a question mark for operations that answer a yes-or-no question. Preserve
the original result through `bel/` when the caller consumes more information.

| Existing expression | Result | Migration |
| --- | --- | --- |
| `(mem 'b '(a b c))` | `(b c)` | Use `(contains? xs item)` in a condition. Keep `bel/mem` to get the tail. |
| `(some odd '(2 3 4))` | `(3 4)` | Use `(any? xs predicate)` in a condition. Keep `bel/some` to get the tail. |
| `(function list)` | `prim` | Use `function?` for a boolean and `bel/function` for the kind. The CWP namespace retains its own `function?` binding. |
| `(no 0)` | `nil` | Use `not` to test for `nil`. Zero is true. |
| `(whole 0)` | `t` | Use `nonnegative-integer?` to include zero. |
| `(int 1/2)` | `nil` | Fractions such as 1/2 satisfy `real?` and `number?`. |
| `(proper nil)` | `t` | Use `list?` for proper lists, including the empty list. |
| `(pair '(a . b))` | `t` | Use `pair?` for a pair even if its tail is an atom. |
| `(string nil)` | `t` | Use `string?`. Both `string?` and `symbol?` accept `nil`, so keep explicit checks for missing values. |

Use `text-to-symbol` and `symbol-to-text` to convert names. Empty text and the text `"nil"` name different symbols.

`to-text` aliases `bel/prs` to preserve the exact printer output.

`(try name expression on-error on-success)` uses `bel/eif` directly. The
expression runs once. The selected branch sees the error or result in
`name`. A successful `nil` still selects the success branch.

Use `define-function` for named functions, `define-macro` for macros and
`function` for anonymous functions. The short forms `def`, `mac` and `fn`
still work. Use `function?` for a boolean or `bel/function` for the original
predicate result.

## Require the Bel prefix for 251 names

Reserve these short names for local use. The qualified operations retain
Bel's behavior. The 25 names with matches deserve individual caller review.

```text
array atom check cls combine common get in join literal parameters parsenum
pop pr push put rand read record source split tokens whilet xar xdr
```

For example, `(bel/get 'key '((key . value)))` returns the entire pair
`(key . value)`. Preserve that contract for association lists. Use
`record/get` only when the input is a record and the caller wants a field
value. Similarly, `bel/join` constructs a pair and `bel/xar` and `bel/xdr`
mutate one. List construction with `prepend` cannot replace those mutations.

The remaining 226 names had no matches in this scan. They include reader
helpers, arithmetic representations, macro machinery, and operations that
may still be used by the interpreter or passed as values.

```text
++ -- ^w accum adjoin afn aif applyf applyprim aref atomic awhen bbuf bel best
bin< bind binding bitc bqex bqexpair bqthru bquote breakc buildnum c* c+ cand
caris catch cbuf cells charint charn chars charstil clean clog2 close coin com
comfns comma comma-at con consif cor cut dec deq digit do1 dock drain eatwhite
enq evmark factor flip foldl foldr for form formfn forms from fuse gets
hard-rdex hug i* i+ i- i/ i0 i1 i10 i16 i2 i< i^ idfn inc ins insert inst
intchar intrac inv ipart irep is isa lastcdr letu list< litnum loc locfns loop
macro make match mev namecs namedups nchar newq nof numi numr of onerr only
open ops outs pairwise parsecom parsed parsei parseint parseno parseslist
parsesr parset parseword part pcase peek pint poll pos prc prelts presc prims
print prn prnice prnum prpair prsimple prstring prsymbol pull pushnew
quasiquote r* r+ r- r/ randlen rdb rdc rddelim rddot rdex rdlist rdtarget
rdword rdwrap readall readas recip reduce rfn rpart rrep runs saferead sigerr
signc simple simplify smark snap snoc spa spd splice sr* sr+ sr- sr/ sr< srden
srinv srnum srone srrecip srzero stat stream swap syn syntax sys table tabloc
tabref tabrem tail tem templates til to trap udrop upon ustring uvar validd
validi validr variable vir virfns vmark wait whitec wipe withfile wrb yc zap
```

Before removing any short name, check the [Bel reference](../../areas/rbel/bel.rbel.md),
captured functions, default arguments, reader tables, generated forms, and
native optimizations. For example, backquote must still construct lists when
a caller binds `cons` locally. Verify the exact global-name difference and
run the reference examples after each change. Coordinate separately with
the planner owner before removing names used there.
