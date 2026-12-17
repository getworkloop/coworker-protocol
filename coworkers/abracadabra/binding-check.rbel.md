# Independent model bindings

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
