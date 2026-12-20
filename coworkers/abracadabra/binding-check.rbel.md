# Independent model bindings

Opening a second conversation should leave the first conversation’s
provider in place. Two local functions return distinct labels. Ask the
first conversation again after the second replies. The answer should
still be `provider-one`.

```rbel code=check
(namespace nil)
(require "host.rbel.md")
(define-function probe/one (key prompt instructions) "provider-one")
(define-function probe/two (key prompt instructions) "provider-two")
(set probe/first (abracadabra/open probe/one "first"))
(set probe/second (abracadabra/open probe/two "second"))
(if (not (= (abracadabra/propose probe/first "a") "provider-one")) (error 'first-binding-failed))
(if (not (= (abracadabra/propose probe/second "b") "provider-two")) (error 'second-binding-failed))
(if (not (= (abracadabra/propose probe/first "c") "provider-one")) (error 'first-binding-changed))
(rbel/write-text "binding-check-passed
" rbel/stdout)
```
