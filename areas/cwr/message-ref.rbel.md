# Read a message through a binding

A program asks for the same post whether the host keeps it here or
reaches it over a network. The host chooses the binding and checks
access. RBel supplies only a resource name. Run the example with
`deno run -A projects/teamworkloop/test_message_ref.ts` after building
[rbel-log](../../projects/teamworkloop/README.md#start-the-host).

## Check the reference before asking the host

This read accepts a binding or a CWP ref. Check the value at the point
of use so text built at runtime follows the same rule as literal text.
The host checks the exact graph and message path before reading.

```rbel code
(namespace nil)
(define-function read--message-ref (reference)
  (let name (if (symbol? reference) (symbol-to-text reference) reference)
    (unless (and (string? name)
                 (or (and (starts-with? name "~") (not (contains? name \:)))
                     (and (starts-with? name "cwp://") (not (contains? (drop name 6) \:)))))
      (error 'invalid-message-ref))
    (rbel/write-text (rbel/capability "write-call" (list 'array "read-message" name)) rbel/stdout)
    (rbel/write-text (list \lf) rbel/stdout)
    (rbel/capability "read-value" (or (rbel/read-line rbel/stdin) (error 'host-closed)))))
```
