# Exact integers for interchange

The functions below carry an integer's decimal digits without constructing a
unary numerator. `rbel/integer/from-text` accepts an optional minus sign and
decimal digits; `rbel/integer/to-text` returns canonical decimal text. The
compact representation is recognized by `number`. Equality signals an error
when its comparison reaches a compact integer, including inside a collection;
it can return a result when an earlier mismatch settles the comparison.
Arithmetic, ordering, numeric indexing, and ordinary
printing of compact integers also signal an error. Use the text function when
sending a compact integer to another system.

Recognition and equality use the same representation check. The numeric
functions capture that check when they are installed; rebinding the private
`rbel/integer/compact?` alias does not change their recognition behavior.
The public `number` and arithmetic bindings remain rebindable as usual.
The constructor uses ordinary Bel integers for magnitudes below 1,000 and the
compact representation for larger magnitudes, so the supported operations can
differ at that boundary.
The constructor copies the input text, and the text function returns a fresh
copy. Changing either string does not change the stored integer.

```rbel example=exact-integer-interchange
(let value (rbel/integer/from-text "9007199254740993")
  (list (number value) (rbel/integer/to-text value)))
=> (t "9007199254740993")

(rbel/integer/to-text (rbel/integer/from-text "-09007199254740993"))
=> "-9007199254740993"

(let text "0009007199254740993"
  (let value (rbel/integer/from-text text)
    (xar (cdr (cdr (cdr text))) \8)
    (rbel/integer/to-text value)))
=> "9007199254740993"

(let value (rbel/integer/from-text "-9007199254740993")
  (let text (rbel/integer/to-text value)
    (xar (cdr text) \8)
    (rbel/integer/to-text value)))
=> "-9007199254740993"

(let value (rbel/integer/from-text "9007199254740993")
  (no (id (rbel/integer/to-text value) (rbel/integer/to-text value))))
=> t

(rbel/integer/to-text (rbel/integer/from-text "-0"))
=> "0"

(rbel/integer/to-text (rbel/integer/from-text "999"))
=> "999"

(rbel/integer/to-text (rbel/integer/from-text "1000"))
=> "1000"

(onerr 'unsupported (+ (rbel/integer/from-text "1000") 1))
=> unsupported

(onerr 'unsupported (+ (rbel/integer/from-text "9007199254740993") 1))
=> unsupported

(onerr 'invalid (rbel/integer/from-text "12.5"))
=> invalid

(let value (rbel/integer/from-text "-18446744073709551616000000000")
  (rbel/integer/to-text value))
=> "-18446744073709551616000000000"

(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (onerr 'unsupported (= (list value) (list 42))))
=> unsupported

(let value (rbel/integer/from-text "9007199254740993")
  (= (list 'a value) (list 'b value)))
=> nil

(let value (rbel/integer/from-text "9007199254740993")
  (= 'first 'different value))
=> nil

(let value (rbel/integer/from-text "9007199254740993")
  (onerr 'unsupported (= 'first 'first value)))
=> unsupported

(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (onerr 'unsupported (mem (list value) (list (list 42)))))
=> unsupported

(let value (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
  (onerr 'unsupported (get (list value) (list (list (list 42) 'found)))))
=> unsupported

(let value (rbel/integer/from-text "9007199254740993")
  (get 'wanted (list (list (list value) 'skipped) '(wanted found))))
=> (wanted found)

(let value (rbel/integer/from-text "9007199254740993")
  (let text (cadr (car (cdr (cdr (cddr value)))))
    (xar text \x)
    (number value)))
=> nil

(let digits (list \1 \2)
  (xdr (cdr digits) digits)
  (number (list 'lit 'num 'foreign 'integer (list 'foreign-integer digits))))
=> nil

(list (type =) (car =) (cadr =) (caddr =))
=> (pair lit prim =)

(let value (rbel/integer/from-text "9007199254740993")
  (onerr 'unsupported (prs value)))
=> unsupported
```
