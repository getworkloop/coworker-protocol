# Nix encoder examples

Run these examples with `rbel test nix-literals nix-package nix-bindings`.
A version supplied as text stays literal even if it looks like Nix code.

```rbel example=nix-literals
(require "stdlib/nix.rbel.md")
=> nil
(nix/encode "v${version} $out \"quoted\" \\")
=> "\"v\\${version} $out \\\"quoted\\\" \\\\\""
(nix/encode (list \lf \cr \tab))
=> "\"\\n\\r\\t\""
(nix/encode "")
=> "\"\""
(nix/encode (nix/items nil))
=> "[]"
(safe (nix/encode (list (rbel/char-from-codepoint 0))))
=> nil
```

The package list combines a reference with a literal path. The document
ends with a newline so a generator can write it straight to a file.

```rbel example=nix-package
(require "stdlib/nix.rbel.md")
=> nil
(= (nix/document
     (list (nix/binding "package"
             (nix/attrs
               (list (nix/trusted "inherit (service) name;")
                     (nix/binding "contents" (nix/items (list (nix/trusted "log") "/bin")))))))
     (nix/trusted "{ inherit package; }"))
   (append "let" (list \lf)
           "  package = {" (list \lf)
           "    inherit (service) name;" (list \lf)
           "    contents = [ log \"/bin\" ];" (list \lf)
           "  };" (list \lf)
           "in { inherit package; }" (list \lf)))
=> t
```

A path selects a nested attribute only when the caller marks it as code.

```rbel example=nix-bindings
(require "stdlib/nix.rbel.md")
=> nil
(nix/encode (nix/binding "a.b" "service.name"))
=> "\"a.b\" = \"service.name\";"
(nix/encode (nix/binding (nix/trusted "a.b") (nix/trusted "service.name")))
=> "a.b = service.name;"
(nix/encode (nix/binding "let" (nix/attrs nil)))
=> "\"let\" = {};"
(safe (nix/attrs (list "inherit root;")))
=> nil
```
