# What a fresh RBel REPL knows

A fresh RBel session exposes 948 names, 369 unqualified and 579 qualified.
Of the unqualified names, 321 initially refer to the same values as their
`bel/` counterparts, including `list`, `def`, and `let`.

The [default vocabulary proposal](default-vocabulary.md) reviews all 321 shared names.

This snapshot uses the namespace changes in the `rbel-vocab-16-definitions`
worktree based on `c8aa0415`. It counts the keys of `globe`. Syntax and
contextual names such as `if`, `quote`, `nil`, `scope`, and `globe` itself
can be used without a row in that list. The arithmetic operators `/`,
`i/`, `r/`, and `sr/` are unqualified.

## List operations

The eight Bel operations below require the `bel/` prefix. Choose the
operation based on the shape of the data.

| Bel expression | For a list | When to keep the Bel operation |
| --- | --- | --- |
| `(bel/car xs)` | `(first xs)` | `bel/car` reads the left side of a pair. |
| `(bel/cdr xs)` | `(rest xs)` | `bel/cdr` can return a non-list value from a dotted pair. |
| `(bel/cadr xs)` | `(second xs)` | Keep the Bel operation for a generalized assignment such as `(set (bel/cadr xs) value)`. |
| `(bel/caddr xs)` | `(third xs)` | Use the qualified name when referring to the original Bel function. |
| `(bel/len xs)` | `(length xs)` | Keep `bel/len` for code that explicitly depends on the Bel binding. |
| `(bel/keep f xs)` | `(filter xs f)` | The argument order changes. Check evaluation order for effectful arguments. |
| `(bel/dedup xs)` | `(unique xs)` | `bel/dedup` also accepts a custom comparison. |
| `(bel/cons item xs)` | `(prepend xs item)` | Keep `bel/cons` for dotted pairs and calls with more than two arguments. |

For a yes-or-no question, use `(contains? items item)` or
`(any? items predicate)`. Use `bel/mem` for custom comparisons and
`bel/mem` or `bel/some` when the caller needs the matching suffix.

## Unqualified names

The [language entry point](../../areas/rbel/rbel.rbel.md#default-vocabulary)
defines these 47 names.

```text
all? any? character? contains? define-function define-macro difference drop duplicates even? filter find first function function? integer? intersection length list? map nonnegative-integer? not nth number? odd? pair? pipeline prepend real? record? remove rest reverse second
sort starts-with? string? subset? symbol-to-text symbol? take text-to-symbol third to-text try union unique
```

`string?` and `symbol?` alias `bel/string` and `bel/symbol`. Both accept `nil`.

Eight short names and their qualified counterparts have different values.
`first` returns an item and `bel/first` takes a count and a list. `map`
takes a list and a transform and `bel/map` takes a function followed by
one or more lists. `function` creates a closure and `bel/function` tests for a callable and returns its kind. `fn` is Bel's function form and `bel/fn` forwards to it.
`drop` takes the list first and `bel/drop` takes the count first.
`find` takes the list first and `bel/find` takes the predicate first.
`sort` takes the list first and `bel/sort` takes the comparator first.
`nth` takes the list first and `bel/nth` takes the one-based index first.

### Application usage before the list migration

Before the migration, a scan of 135 RBel Markdown files found 91 of the 334 shared names
immediately after an opening parenthesis in code fences. The table shows
the 79 that still share bindings. The scan excludes
the RBel implementation, bootstrap, performance project, planner paths,
results directories, pending blocks and examples. It can count quoted data
and parameters, and misses higher-order and generated uses. Treat these
counts as places to start reading. A zero count does not establish safety
for removal.

| Name | Files | Occurrences |
| --- | ---: | ---: |
| `list` | 90 | 1230 |
| `def` | 80 | 460 |
| `set` | 77 | 543 |
| `=` | 67 | 343 |
| `no` | 66 | 321 |
| `let` | 59 | 378 |
| `err` | 58 | 353 |
| `id` | 46 | 227 |
| `and` | 44 | 228 |
| `append` | 44 | 149 |
| `withs` | 40 | 100 |
| `or` | 29 | 79 |
| `prs` | 24 | 56 |
| `safe` | 24 | 59 |
| `mem` | 23 | 84 |
| `do` | 19 | 37 |
| `o` | 19 | 53 |
| `string` | 19 | 37 |
| `+` | 18 | 48 |
| `get` | 17 | 62 |
| `put` | 16 | 80 |
| `with` | 14 | 34 |
| `parameters` | 13 | 17 |
| `rev` | 13 | 23 |
| `all` | 10 | 59 |
| `unless` | 10 | 44 |
| `eif` | 9 | 10 |
| `t` | 9 | 15 |
| `while` | 9 | 18 |
| `<` | 8 | 16 |
| `>` | 8 | 13 |
| `pair` | 8 | 24 |
| `xar` | 8 | 14 |
| `<=` | 7 | 8 |
| `proper` | 7 | 40 |
| `some` | 7 | 12 |
| `apply` | 6 | 10 |
| `cddr` | 6 | 22 |
| `int` | 6 | 9 |
| `symbol` | 6 | 31 |
| `when` | 6 | 25 |
| `check` | 5 | 8 |
| `join` | 5 | 6 |
| `nom` | 5 | 22 |
| `-` | 4 | 8 |
| `pop` | 4 | 6 |
| `sym` | 4 | 4 |
| `array` | 3 | 13 |
| `common` | 3 | 3 |
| `dups` | 3 | 14 |
| `each` | 3 | 3 |
| `push` | 3 | 4 |
| `read` | 3 | 4 |
| `>=` | 2 | 2 |
| `atom` | 2 | 5 |
| `cls` | 2 | 4 |
| `type` | 2 | 2 |
| `xdr` | 2 | 5 |
| `*` | 1 | 1 |
| `/` | 1 | 1 |
| `abs` | 1 | 1 |
| `begins` | 1 | 1 |
| `combine` | 1 | 1 |
| `in` | 1 | 5 |
| `last` | 1 | 1 |
| `literal` | 1 | 1 |
| `mod` | 1 | 2 |
| `parsenum` | 1 | 2 |
| `pr` | 1 | 1 |
| `rand` | 1 | 1 |
| `record` | 1 | 1 |
| `rem` | 1 | 1 |
| `repeat` | 1 | 1 |
| `set-unsafe` | 1 | 4 |
| `source` | 1 | 1 |
| `split` | 1 | 2 |
| `tokens` | 1 | 2 |
| `whilet` | 1 | 1 |
| `whole` | 1 | 1 |

### Other shared values

```text
++ -- ^w accum adjoin afn aif applyf applyprim aref atomic awhen bbuf bel best
bin< bind binding bitc bqex bqexpair bqthru bquote breakc buildnum c* c+ cand
caris case catch cbuf ceil cells char charint charn chars charstil clean clog2
close coin com comfns comma comma-at compose con consif cor cut dec deq digit do1
dock drain eatwhite enq even evmark factor flip floor foldl foldr for form formfn
forms from fuse gets hard-rdex hug i* i+ i- i/ i0 i1 i10 i16 i2 i< i^
idfn iflet inc ins insert inst intchar intrac inv ipart irep is isa lastcdr letu
list< litnum loc locfns loop mac macro make match max mev min namecs namedups
nchar newq nof number numi numr odd of onerr only open ops outs pairwise
parsecom parsed parsei parseint parseno parseslist parsesr parset parseword part
pcase peek pint poll pos prc prelts presc prims print prn prnice prnum prpair
prsimple prstring prsymbol pull pushnew quasiquote r* r+ r- r/ randlen rdb rdc
rddelim rddot rdex rdlist rdtarget rdword rdwrap readall readas real recip reduce require
rfn round rpart rrep runs saferead sigerr signc simple simplify smark snap snoc
spa spd splice sr* sr+ sr- sr/ sr< srden srinv srnum srone srrecip srzero stat
stream swap syn syntax sys table tabloc tabref tabrem tail tem templates til to
trap udrop upon ustring uvar validd validi validr variable vir virfns vmark wait
whenlet whitec wipe withfile wrb yc zap
```

## Qualified names

Every shared name above also appears under `bel/`. The seven forwarding
macros with no short global are `bel/if`, `bel/quote`, `bel/where`,
`bel/dyn`, `bel/after`, `bel/ccc`, and `bel/thread`.

### `bel/` (345)

```text
bel/* bel/+ bel/++ bel/- bel/-- bel// bel/< bel/<= bel/= bel/> bel/>= bel/^w
bel/abs bel/accum bel/adjoin bel/afn bel/after bel/aif bel/all bel/and bel/append
bel/apply bel/applyf bel/applyprim bel/aref bel/array bel/atom bel/atomic
bel/awhen bel/bbuf bel/begins bel/bel bel/best bel/bin< bel/bind bel/binding
bel/bitc bel/bqex bel/bqexpair bel/bqthru bel/bquote bel/breakc bel/buildnum
bel/c* bel/c+ bel/caddr bel/cadr bel/cand bel/car bel/caris bel/case bel/catch
bel/cbuf bel/ccc bel/cddr bel/cdr bel/ceil bel/cells bel/char bel/charint
bel/charn bel/chars bel/charstil bel/check bel/clean bel/clog2 bel/close bel/cls
bel/coin bel/com bel/combine bel/comfns bel/comma bel/comma-at bel/common
bel/compose bel/con bel/cons bel/consif bel/cor bel/cut bel/dec bel/dedup bel/def
bel/deq bel/digit bel/do bel/do1 bel/dock bel/drain bel/drop bel/dups bel/dyn
bel/each bel/eatwhite bel/eif bel/enq bel/err bel/even bel/evmark bel/factor
bel/find bel/first bel/flip bel/floor bel/fn bel/foldl bel/foldr bel/for bel/form
bel/formfn bel/forms bel/from bel/function bel/fuse bel/get bel/gets bel/hard-rdex
bel/hug bel/i* bel/i+ bel/i- bel/i/ bel/i0 bel/i1 bel/i10 bel/i16 bel/i2 bel/i<
bel/i^ bel/id bel/idfn bel/if bel/iflet bel/in bel/inc bel/ins bel/insert bel/inst
bel/int bel/intchar bel/intrac bel/inv bel/ipart bel/irep bel/is bel/isa bel/join
bel/keep bel/last bel/lastcdr bel/len bel/let bel/letu bel/list bel/list<
bel/literal bel/litnum bel/load bel/loc bel/locfns bel/loop bel/mac bel/macro
bel/make bel/map bel/match bel/max bel/mem bel/mev bel/min bel/mod bel/namecs
bel/namedups bel/nchar bel/newq bel/no bel/nof bel/nom bel/nth bel/number bel/numi
bel/numr bel/o bel/odd bel/of bel/onerr bel/only bel/open bel/ops bel/or bel/outs
bel/pair bel/pairwise bel/parameters bel/parsecom bel/parsed bel/parsei
bel/parseint bel/parseno bel/parsenum bel/parseslist bel/parsesr bel/parset
bel/parseword bel/part bel/pcase bel/peek bel/pint bel/poll bel/pop bel/pos bel/pr
bel/prc bel/prelts bel/presc bel/prims bel/print bel/prn bel/prnice bel/prnum
bel/proper bel/prpair bel/prs bel/prsimple bel/prstring bel/prsymbol bel/pull
bel/push bel/pushnew bel/put bel/quasiquote bel/quote bel/r* bel/r+ bel/r- bel/r/
bel/rand bel/randlen bel/rdb bel/rdc bel/rddelim bel/rddot bel/rdex bel/rdlist
bel/rdtarget bel/rdword bel/rdwrap bel/read bel/readall bel/readas bel/real
bel/recip bel/record bel/reduce bel/rem bel/repeat bel/require bel/rev bel/rfn bel/round
bel/rpart bel/rrep bel/runs bel/safe bel/saferead bel/set bel/set-unsafe
bel/sigerr bel/signc bel/simple bel/simplify bel/smark bel/snap bel/snoc bel/some
bel/sort bel/source bel/spa bel/spd bel/splice bel/split bel/sr* bel/sr+ bel/sr-
bel/sr/ bel/sr< bel/srden bel/srinv bel/srnum bel/srone bel/srrecip bel/srzero
bel/stat bel/stream bel/string bel/swap bel/sym bel/symbol bel/syn bel/syntax
bel/sys bel/t bel/table bel/tabloc bel/tabref bel/tabrem bel/tail bel/tem
bel/templates bel/thread bel/til bel/to bel/tokens bel/trap bel/type bel/udrop
bel/unless bel/upon bel/ustring bel/uvar bel/validd bel/validi bel/validr
bel/variable bel/vir bel/virfns bel/vmark bel/wait bel/when bel/whenlet bel/where
bel/while bel/whilet bel/whitec bel/whole bel/wipe bel/with bel/withfile bel/withs
bel/wrb bel/xar bel/xdr bel/yc bel/zap
```

### `std/` (136)

```text
std/io/read-text std/json/check-required std/json/conversion/items
std/json/conversion/on-read std/json/conversion/properties
std/json/conversion/property std/json/decode std/json/encode std/json/first-fields
std/json/last-fields std/json/reader/after-object-colon
std/json/reader/check-properties std/json/reader/check-required-names
std/json/reader/check-schema std/json/reader/control-character?
std/json/reader/default-check-required std/json/reader/default-check-schema
std/json/reader/default-control-character? std/json/reader/default-field
std/json/reader/default-kind std/json/reader/default-node-array
std/json/reader/default-node-object std/json/reader/default-node-value
std/json/reader/default-string-character std/json/reader/default-string-escape
std/json/reader/digit? std/json/reader/exponent std/json/reader/integer-spelling
std/json/reader/kind std/json/reader/literal std/json/reader/literal-value
std/json/reader/next-character std/json/reader/node std/json/reader/node-array
std/json/reader/node-array-items std/json/reader/node-object
std/json/reader/node-object-items std/json/reader/node-value
std/json/reader/number std/json/reader/number-end std/json/reader/object-field
std/json/reader/object-key std/json/reader/read-scalar
std/json/reader/require-digits std/json/reader/skip-digits
std/json/reader/skip-whitespace std/json/reader/string
std/json/reader/string-character std/json/reader/string-escape
std/json/reader/value std/json/reader/whitespace?
std/json/schema/additional-properties std/json/schema/all-of
std/json/schema/anchor std/json/schema/any-of std/json/schema/any-value
std/json/schema/const std/json/schema/contains std/json/schema/decode
std/json/schema/default std/json/schema/definition std/json/schema/definitions
std/json/schema/dependency std/json/schema/dependent-required
std/json/schema/dependent-schema std/json/schema/dependent-schemas
std/json/schema/deprecated std/json/schema/description std/json/schema/else
std/json/schema/enum std/json/schema/examples std/json/schema/exclusive-maximum
std/json/schema/exclusive-minimum std/json/schema/external std/json/schema/format
std/json/schema/id std/json/schema/if std/json/schema/items
std/json/schema/max-contains std/json/schema/max-items std/json/schema/max-length
std/json/schema/max-properties std/json/schema/maximum
std/json/schema/min-contains std/json/schema/min-items std/json/schema/min-length
std/json/schema/min-properties std/json/schema/minimum std/json/schema/multiple-of
std/json/schema/not std/json/schema/one-of std/json/schema/pattern
std/json/schema/pattern-properties std/json/schema/prefix-items
std/json/schema/properties std/json/schema/property std/json/schema/property-names
std/json/schema/read-only std/json/schema/ref
std/json/schema/reject-additional-properties std/json/schema/reject-contains
std/json/schema/reject-definition std/json/schema/reject-dependent-schema
std/json/schema/reject-else std/json/schema/reject-if std/json/schema/reject-items
std/json/schema/reject-property std/json/schema/reject-property-names
std/json/schema/reject-then std/json/schema/required std/json/schema/schema-value
std/json/schema/then std/json/schema/title std/json/schema/type
std/json/schema/types/array std/json/schema/types/boolean
std/json/schema/types/integer std/json/schema/types/null
std/json/schema/types/number std/json/schema/types/object
std/json/schema/types/string std/json/schema/unique-items std/json/schema/version
std/json/schema/write-only std/json/writer/array std/json/writer/integer
std/json/writer/number std/json/writer/object std/json/writer/ordinary-number
std/json/writer/value std/profile/start std/profile/stop std/toml/encode
std/trace/start std/trace/stop std/yaml/encode
```

### `rbel/` (82)

```text
rbel/args rbel/capability rbel/char-codepoint rbel/char-from-codepoint
rbel/deadline rbel/decimal/compact? rbel/decimal/from-text
rbel/decimal/native-compact? rbel/decimal/to-text rbel/exact/native-arithmetic
rbel/exact/native-compare rbel/exact/native-decimal-text rbel/exact/native-format
rbel/exact/native-materialize rbel/exact/native-part rbel/exact/native?
rbel/executable rbel/file-matches? rbel/getenv rbel/integer/canonical-text
rbel/integer/compact? rbel/integer/digit rbel/integer/finite-spine
rbel/integer/from-text rbel/integer/native-compact? rbel/integer/public-abs
rbel/integer/public-add rbel/integer/public-ceil rbel/integer/public-divide
rbel/integer/public-floor rbel/integer/public-int rbel/integer/public-inv
rbel/integer/public-ipart rbel/integer/public-multiply rbel/integer/public-number
rbel/integer/public-numi rbel/integer/public-numr rbel/integer/public-pint
rbel/integer/public-prsimple rbel/integer/public-real rbel/integer/public-recip
rbel/integer/public-rpart rbel/integer/public-subtract rbel/integer/public-whole
rbel/integer/reference-abs rbel/integer/reference-add rbel/integer/reference-ceil
rbel/integer/reference-divide rbel/integer/reference-floor
rbel/integer/reference-int rbel/integer/reference-inv rbel/integer/reference-ipart
rbel/integer/reference-multiply rbel/integer/reference-number
rbel/integer/reference-numi rbel/integer/reference-numr
rbel/integer/reference-pint rbel/integer/reference-prsimple
rbel/integer/reference-real rbel/integer/reference-real-compare
rbel/integer/reference-recip rbel/integer/reference-rpart
rbel/integer/reference-subtract rbel/integer/reference-whole
rbel/integer/strip-zeroes rbel/integer/text-valid rbel/integer/to-text rbel/json
rbel/loader/loaded? rbel/printable? rbel/read-line rbel/replace-files rbel/stderr rbel/stdin
rbel/stdout rbel/subprocess rbel/temp-directory rbel/trace rbel/unicode-char-order
rbel/unicode-stream-entry rbel/warn rbel/write-text
```

### `record/` (6)

```text
record/create record/get record/merge record/with record/with-entry record/without
```

### `subprocess/` (6)

```text
subprocess/kill subprocess/pid subprocess/read-line subprocess/start
subprocess/status subprocess/wait
```

### `json/` (2)

```text
json/decode json/encode
```

### `deprecated/` (2)

```text
deprecated/json/decode deprecated/json/encode
```

## Recheck a build

In a fresh REPL, run this expression before defining any names. It prints
one name per row and advances a local cursor. Compare with the same expression
passed to `coworkers/bin/rbel --eval`.

```bel
(let rows globe (while rows (prn (first (pop rows)))))
```

For each short name with a matching qualified name, compare the values
in the two rows. For example, these checks return `t` and `nil` respectively.

```bel
(id (bel/cdr (get 'list globe id)) (bel/cdr (get 'bel/list globe id)))
(id (bel/cdr (get 'first globe id)) (bel/cdr (get 'bel/first globe id)))
```

Identity at startup does not imply that rebinding one name changes the
other. The [bootstrap](../../coworkers/rbel-bootstrap/document.rs) installs
the qualified names before RBel defines its own vocabulary.
