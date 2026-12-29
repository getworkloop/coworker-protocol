# One disposable TeamWorkloop graph

The package builder runs this document with rbel-log. Each output line is
one argument after io.ts. The launcher enters a private, writable state
directory before starting Deno. Only the port varies at launch (0 asks
the OS to choose). Keep the listener on loopback, including in the image.

```rbel code
(namespace nil)
(define-function host (room address port)
  (list "chat" "host" room "--status" "--bind" address "--port" port))
(map (host "room" "127.0.0.1" "8142")
  (function (argument)
    (rbel/write-text (append argument (list \lf)) rbel/stdout)))
```
