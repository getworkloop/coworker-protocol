# Inspect and change a saved roster

A trusted project supplies the caller's session. Pass arguments as data.
Each command opens the same graph from its pack and local log.

```rbel code
(namespace graph-terminal)
(define-function json-member ((name actions))
  (list 'object (list "ref" (symbol-to-text name))
                (list "actions" (prepend (map actions symbol-to-text) 'array))))

; Preserve the CLI's list spelling, including nil for an empty action list.
(define-function list-text (items)
  (if items
      (append "(" (first items)
        (apply append (map (rest items) (function (item) (append " " item)))) ")")
      "nil"))

(define-function text-member ((name actions))
  (list-text (list (symbol-to-text name) (list-text (map actions symbol-to-text)))))

(define-function run (args json)
  (if (= args '("list-coworkers"))
      (let roster (cwr/list--coworkers (project/graph-session))
        (if json (prepend (map roster json-member) 'array)
            (list-text (map roster text-member))))
      (and (= (length args) 5)
           (= (take args 2) '("create-coworker" "--name"))
           (= (first (drop args 3)) "--integration")
           (third args) (first (drop args 4)))
      (let name (symbol-to-text
                  (cwr/create--coworker (project/graph-session)
                    (text-to-symbol (third args)) (text-to-symbol (first (drop args 4)))))
        (if json (list 'object (list "ref" name)) name))
      (error "expected list-coworkers or create-coworker --name NAME --integration REF")))
(export run)
```
