# Independent model bindings

```rbel code=check
(namespace nil)
(load "host.rbel.md")
(def probe/one (key prompt instructions) "provider-one")
(def probe/two (key prompt instructions) "provider-two")
(set probe/first (abracadabra/open probe/one "first"))
(set probe/second (abracadabra/open probe/two "second"))
(if (no (= (abracadabra/propose probe/first "a") "provider-one")) (err 'first-binding-failed))
(if (no (= (abracadabra/propose probe/second "b") "provider-two")) (err 'second-binding-failed))
(if (no (= (abracadabra/propose probe/first "c") "provider-one")) (err 'first-binding-changed))
(rbel/write-text "binding-check-passed
" rbel/stdout)
```
