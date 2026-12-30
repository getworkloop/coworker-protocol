# Caller authority for a Mesh purchase

The authenticated principal comes from the embedding service. The operator
installs one local resource, its destination and the allowed budget. A Mesh
quote, wallet signature or settlement receipt cannot add a resource reader.
The operator can leave receipt access in place while disabling new spending.

```rbel code
(namespace nil)
(require "~cwr")

(define-function participant (name)
  (cwp/define--coworker
    (record/create 'ref name 'integrations (list (list name 'local 'session))
                   'default_integration name)))

(define-function authorize (principal resource target tool operation policy cost state)
  (with ((owner ref destination action permissions per-call budget) (json/decode policy)
         (maximum hold estimate) (json/decode cost)
         (committed reserved) (json/decode state)
         allowed (and (= owner principal) (= ref resource))
         buying (= operation "reserve")
         right (if buying 'purchase 'receipt)
         pack (cwp/define--pack
                (record/create 'ref 'inference
                  'coworkers (map '(operator client) participant)
                  'capabilities '(read-resource purchase receipt)
                  'resources (list (list 'endpoint
                    (record/create 'readers (if allowed '(client operator) '(operator))
                      'data (record/create 'ref ref 'target destination 'tool action))))))
         graph (cwr/create--graph pack 'operator
                 (record/create 'ref 'local 'runtime_ref 'local 'parameters nil
                   'grants (list (list 'access 'client
                     (append '(read-resource)
                       (when (contains? permissions "purchase") '(purchase))
                       (when (contains? permissions "receipt") '(receipt))))))
                 '((local session nil)))
         caller (cwr/open--session graph 'client)
         grants (cwr/get--session-grants caller)
         endpoint (cwr/read--resource caller (cwr/get--graph-resource-ref graph 'endpoint)))
    (cwr/authorize--operation caller right grants)
    (unless (and allowed (= resource (record/get endpoint 'ref))
                 (= target (record/get endpoint 'target)) (= tool (record/get endpoint 'tool)))
      (error 'wrong-resource))
    (when buying
      (unless (and (<= 0 estimate) (<= estimate maximum) (<= 0 hold) (<= hold maximum)
                   (<= maximum per-call) (<= (+ committed reserved maximum) budget))
        (error 'budget-exceeded)))
    (list "allow")))
```

A receipt view uses the existing generic BFDS controls. Only an authorized
read supplies the state and reference. A successful payment is not evidence
that an inference succeeded.

```rbel code
(define-function receipt-controls (state reference clearing)
  (append (list (list "heading" "Payment") (list "badge" state))
          (unless (= state "pending") (list (list "text" reference)))
          (when (= state "cleared") (list (list "text" clearing)))))
```
