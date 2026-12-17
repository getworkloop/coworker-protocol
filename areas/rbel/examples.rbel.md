# Bel examples in RBel

These examples adapt Paul Graham’s launch transcript and its four definitions.
Each group shows a different part of Bel, from building lists to updating
arrays. The nested-list setup appears just before the checks that use
it. Fences that still need language support are marked `pending`. [Bel Examples for Lisp Programmers](https://sep.turbifycdn.com/ty/cdn/paulgraham/belexamples.txt?t=1772732230)

## Build and inspect lists

With several arguments, `cons` puts each leading argument in front of
the final tail. A character can go in front of a string because a string
is a list of characters.

```rbel example=lists-and-strings
(bel/cons 'red 'green '(blue gold silver))
=> (red green blue gold silver)

(bel/cons \b "el")
=> "bel"
```

Calling a number on a list selects the element at that one-based position.

```rbel example=call-a-number-on-a-list pending
(3 '(north east south west))
=> south
```

Set `route` to a list containing two nested pairs.

```rbel example=set-a-nested-list
(set route '(start (left right) middle (up down)))
=> (start (left right) middle (up down))
```

`find` returns the first nested pair. Using the same search as the place
for `pop` removes that pair’s first item from `route`.

```rbel example=pop-a-nested-item pending
(find route pair?)
=> (left right)

(pop (find route pair?))
=> left

route
=> (start (right) middle (up down))
```

Compose `sort` and `unique` to put the characters in order before
removing repeats.

```rbel example=sort-and-deduplicate-characters pending
(unique (sort "mississippi" <))
=> "imps"
```

## Work with exact numbers

Bel can add a decimal and a ratio exactly. `upon` holds the same two
operands for each function, so `map` applies the four arithmetic
operators in order.

```rbel example=exact-arithmetic pending
(+ .15 17/20)
=> 1

(map (list + - * /) (upon 8 4))
=> (12 4 32 2)
```

## Bind names and describe argument shapes

`let` binds a name to a value. A destructuring pattern can bind members
of a nested list and collect the remaining items. The reader currently
treats the quoted `80` as a symbol.

```rbel example=local-bindings
(let label 'left
  (bel/cons label 'right))
=> (left . right)

(let ((host port) . tags) '((local 80) ready)
  (list host port tags))
=> (local 80 (ready))
```

`with` binds several names for the same body.

```rbel example=bind-several-names pending
(bel/with (width 3 height 5)
  (+ width height))
=> 8
```

An anonymous function can accept an argument and use it to build a pair.

```rbel example=call-an-anonymous-function
((fn (item) (bel/cons item 'branch)) 'leaf)
=> (leaf . branch)
```

An argument predicate can be named in the parameter list or passed as a
separate argument. The integer check raises `mistype` for `'leaf`.

```rbel example=typed-function-arguments pending
((fn (item|symbol) (cons item 'branch)) 'leaf)
=> (leaf . branch)

((fn (item|int) (cons item 'branch)) 'leaf)
err> "Error: mistype"

((fn (accepts item|accepts) (cons item 'branch)) sym 'leaf)
=> (leaf . branch)
```

## Generate names and apply operators

The first anonymous macro assigns to a name supplied by its caller.
The second builds a name by appending `"ment"` to the input symbol
and uses the generated name as the destination of `set`.

```rbel example=macros-and-generated-names pending
((macro (place) `(set ,place 9)) marked)
=> 9

marked
=> 9

(let derived-name (macro (stem) (text-to-symbol (append (symbol-to-text stem) "ment")))
  (set (derived-name move) 12))
=> 12

movement
=> 12
```

`apply` passes a list of arguments to `or`.

```rbel example=apply-or
(apply or '(nil t))
=> t
```

The predicate built with `of` compares the lengths of candidate lists.
The `!` shorthand passes a quoted argument to the function returned by `part`.

```rbel example=applying-and-combining-operators pending
(best (of > len) '((red green) (red green blue) (red)))
=> (red green blue)

(!4 (part + 3))
=> 7
```

## Read an expression back from a file

`to` sends output to a file. `from` reads from that same file.
The example uses a relative path so it can be tried in a scratch
directory.

```rbel example=round-trip-a-file pending
(to "rbel-example-output.txt" (print 'greeting))
=> nil

(from "rbel-example-output.txt" (read))
=> greeting
```

## Look up and update table entries

A table acts as a function of its keys. Here `map` looks up both
counts, then `++` increments each entry in place. The final lookup
reads the updated count for `pears`.

```rbel example=table-lookup-and-increment pending
(set counts (table))
=> (lit tab)

(set counts!apples 4 counts!pears 7)
=> 7

(map '(apples pears) counts)
=> (4 7)

(map '(apples pears) ++:counts)
=> (5 8)

counts!pears
=> 8
```

## Address and swap array rows

Create a two-by-two array with a default value of zero. Fill each
cell with a number made from its row and column. The value at
`(grid 1 1)` moves from 101 to 201 when the rows swap.

```rbel example=fill-and-swap-array-rows pending
(set grid (array '(2 2) 0))
=> (lit arr (lit arr 0 0) (lit arr 0 0))

(grid 1 1)
=> 0

(for row 1 2
  (for column 1 2
    (set (grid row column) (+ (* 100 row) column))))
=> nil

(grid 1 1)
=> 101

(swap (grid 1) (grid 2))
=> (lit arr 101 102)

(grid 1 1)
=> 201
```

## Define partial application

`bind-first` saves a function and its leading arguments. Calling the
returned function appends the later arguments and applies the original
function to the complete list.

```rbel code=bind-first pending
(def bind-first (function . leading)
  (fn later
    (let arguments (append leading later)
      (apply function arguments))))
```

## Sort by inserting into an ordered list

`insert-ordered` keeps the existing elements ahead of the new item
until the comparator says where the item belongs. It assumes the
input list is already ordered. `insertion-sort` binds the comparator
once and folds over the input from left to right, starting with an
empty ordered list.

```rbel code=insertion-sort pending
(def insert-ordered (before? item ordered)
  (if (not ordered)
      (join item nil)
      (let first-item (car ordered)
        (if (before? item first-item)
            (join item ordered)
            (join first-item (insert-ordered before? item (cdr ordered)))))))

(def insertion-sort (before? items)
  (let insert-item (bind-first insert-ordered before?)
    (foldl (fn (ordered item) (insert-item item ordered)) nil items)))
```

## Remove the first item at a place

`take-front` illustrates the mechanism behind `pop`. It resolves the
place once to a cell and a side, reads the list at that side, then
writes back the tail. The macro returns the item it removed. Its
temporary names are fresh so they cannot capture names from the
caller.

```rbel code=take-front pending
(mac take-front (place)
  (letu location
    (letu items
      `(let ,location (where ,place)
         (let ,items (if (id (cadr ,location) 'a)
                         (car (car ,location))
                         (cdr (car ,location)))
           (if (id (cadr ,location) 'a)
               (xar (car ,location) (cdr ,items))
               (xdr (car ,location) (cdr ,items)))
           (car ,items))))))
```
