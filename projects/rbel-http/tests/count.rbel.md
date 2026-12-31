```rbel code
(namespace server)
(set visits "")
(define-function handle (request)
  (if (= request "GET /fail")
      (bel/err (quote test-failure))
      (do (set visits (append visits "!"))
          (append "café " request visits))))
(export handle)
```
