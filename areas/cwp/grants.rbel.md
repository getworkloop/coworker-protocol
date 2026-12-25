# Decide whether a grant permits an operation

A caller supplies the current rules and the scopes that apply to the
request. Each rule names an effect, recipient, scope and operation.
At least one matching rule must allow the operation. Any matching denial
wins, regardless of rule order.

The caller determines which scopes apply. For example, a conversation
host supplies the destination and its ancestors. A different host can
supply a single resource. The evaluator never follows links or adds a
recipient on its own.

```rbel code
(namespace cwp/grants)

(define-function permits? (rules actor scopes operation)
  (let matches (filter rules (function ((effect recipient scope capability))
                 (and (= recipient actor) (= operation capability) (contains? scopes scope))))
    (and matches (all? matches (function (rule) (= "allow" (first rule)))))))
(export permits?)
```
