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

(define-function edits (args)
  (let changes nil
    (while args
      (let (flag value . rest) args
        (unless value (error 'invalid-edit))
        (let field (if (= flag "--default") 'default_integration
                       (= flag "--model") 'model
                       (= flag "--instructions") 'instructions (error 'invalid-edit))
          (when (get field changes) (error 'invalid-edit))
          (bel/push (list field (if (identical? field 'default_integration)
                                   (text-to-symbol value) value)) changes))
        (set args rest)))
    changes))

(define-function describe (session name)
  (let worker (cwr/read--resource session name)
    (list 'object (list "ref" (symbol-to-text name))
      (list "default" (symbol-to-text (record/get worker 'default_integration)))
      (list "integrations" (bel/cons 'array
        (map (record/get worker 'integrations)
          (function ((route adapter mode))
            (list 'object (list "ref" (symbol-to-text route))
              (list "adapter" (symbol-to-text adapter))
              (list "instructions" (or (record/get (record/get worker 'integration_instructions) route) 'null))
              (list "model" (or (record/get (record/get (record/get worker 'integration_preferences) route) 'model) 'null))))))))))

(define-function run (args json)
  (if (= args '("list-coworkers"))
      (let roster (cwr/list--coworkers (project/graph-session))
        (if json (prepend (map roster json-member) 'array)
            (list-text (map roster text-member))))
      (and (= (length args) 2) (= (first args) "show-coworker") (second args))
      (let info (describe (project/graph-session) (text-to-symbol (second args)))
        (if json info (std/json/encode-tagged info)))
      (and (= (second args) "--name") (third args)
           (or (and (= (first args) "duplicate-coworker") (= (length args) 5)
                    (= (first (drop args 3)) "--from") (first (drop args 4)))
               (and (= (first args) "edit-coworker") (> (length args) 3))))
      (with (name (text-to-symbol (third args))
             result (if (= (first args) "duplicate-coworker")
                      (cwr/duplicate--coworker (project/graph-session) name (text-to-symbol (first (drop args 4))))
                      (cwr/edit--coworker (project/graph-session) name (edits (drop args 3)))))
        (if json (list 'object (list "ref" (symbol-to-text result))) (symbol-to-text result)))
      (error "expected list-coworkers, show-coworker NAME, duplicate-coworker --name NAME --from SOURCE or edit-coworker --name NAME with --default, --instructions or --model")))
(export run)
```
