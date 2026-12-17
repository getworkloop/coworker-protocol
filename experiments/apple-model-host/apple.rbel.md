# Apple model adapter prototype

The host keeps a model session for each conversation key. Requests and replies
are JSON lines. The caller supplies instructions and prompt text.

```rbel code=apple-adapter
(namespace nil)
(set apple/server nil)
(set apple/request-number nil)
(set apple/timeout-seconds 120)

(define-function apple/shutdown ()
  (if apple/server
      (let (process output input errors) apple/server
        (set apple/server nil)
        (subprocess/kill process t)
        (bel/cls input)
        (subprocess/wait process)
        (bel/cls output)))
  nil)

(define-function apple/field (object key)
  (if (and (pair? object) (identical? (first object) 'object))
      (record/get (rest object) key)))

(define-function apple/turn (key prompt instructions)
  (try result (apple/run-turn key prompt instructions)
    (do (apple/shutdown) (error result))
    result))

(define-function apple/next-id (digits)
  (if (not digits) "1"
      (identical? (first digits) \9) (prepend (apple/next-id (rest digits)) \0)
      (prepend (rest digits) (second (bel/mem (first digits) "0123456789")))))

(define-function apple/run-turn (key prompt instructions)
  (if (not apple/server)
      (set apple/server (subprocess/start nil nil 'inherit
                          (or (rbel/getenv "RBEL_APPLE_HOST") (error 'missing-apple-host)))))
  (set apple/request-number (apple/next-id apple/request-number))
  (let request-id (append "apple-" (reverse apple/request-number))
    (let request (list 'object (list "id" request-id) (list "key" key)
                       (list "instructions" instructions) (list "prompt" prompt))
      (rbel/write-text (append (deprecated/json/encode request) (list \lf)) (third apple/server)))
    (let line (subprocess/read-line (second apple/server) (rbel/deadline apple/timeout-seconds))
      (if (identical? line 'timeout) (error 'apple-timeout))
      (if (not line) (error 'apple-host-closed))
      (let response (deprecated/json/decode line)
        (if (not (= request-id (apple/field response "id"))) (error 'apple-response-id-mismatch))
        (if (apple/field response "error") (error (apple/field response "error")))
        (let text (apple/field response "text")
          (if (not (string? text)) (error 'apple-missing-text))
          text)))))
```
