# Cost of recognizing a positive ten-digit integer

Prepare the digits and the single comma before each check.
These subcalls overlap and their times must not be added.

```rbel code=setup
(set probe/spelling "1796998502" probe/input "1796998502," probe/zero (len nil))
```

```rbel id=number-end example
(std/json/reader/number-end probe/input)
=> ","
```

```rbel id=skip-digits example
(std/json/reader/skip-digits probe/input)
=> ","
```

```rbel id=split-power example
(split (fn (c) (in c \e \E)) probe/spelling)
=> ("1796998502" nil)
```

```rbel id=select-digits example
(keep std/json/reader/digit? probe/spelling)
=> "1796998502"
```

```rbel id=zero-test example
(all (fn (c) (id c \0)) probe/spelling)
=> nil
```

```rbel id=split-point example
(split (fn (c) (id c \.)) probe/spelling)
=> ("1796998502" nil)
```

```rbel id=integer-spelling example
(std/json/reader/integer-spelling probe/spelling probe/zero)
=> ((lit num foreign integer (foreign-integer "1796998502")))
```

```rbel id=from-text example
(rbel/integer/from-text probe/spelling)
=> (lit num foreign integer (foreign-integer "1796998502"))
```

```rbel id=ten-digit example
(std/json/reader/number probe/input)
=> ((lit num foreign integer (foreign-integer "1796998502")) ",")
```
