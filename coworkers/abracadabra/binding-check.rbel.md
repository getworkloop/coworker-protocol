# Independent model bindings

```rbel code=check
(namespace nil)
(require "host.rbel.md")
(def probe/one (key prompt instructions) "provider-one")
(def probe/two (key prompt instructions) "provider-two")
(set probe/first (abracadabra/open probe/one "first"))
(set probe/second (abracadabra/open probe/two "second"))
(if (not (= (abracadabra/propose probe/first "a") "provider-one")) (err 'first-binding-failed))
(if (not (= (abracadabra/propose probe/second "b") "provider-two")) (err 'second-binding-failed))
(if (not (= (abracadabra/propose probe/first "c") "provider-one")) (err 'first-binding-changed))
(rbel/write-text "binding-check-passed
" rbel/stdout)
```
