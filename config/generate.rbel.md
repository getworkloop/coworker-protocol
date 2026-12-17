# Generate or check repository files

Load this helper from a configuration document. Call `config/document` with its
repository-relative document path and a function of no arguments. The
function validates the configuration and returns a list of `(path text)`
pairs. Keep it free of writes so `--check` stays read-only.

Reject malformed outputs and repeated paths before comparing or publishing.

```rbel code=validate
(namespace nil)

(define-function config/validate (outputs seen)
  (when outputs
    (let entry (first outputs)
      (unless (and (list? entry) (= (length entry) 2)
                   (first entry) (string? (first entry)) (string? (second entry)))
        (error "Expected a nonempty output path and text"))
      (when (contains? seen (first entry))
        (error (append "Duplicate output path: " (first entry))))
      (config/validate (rest outputs) (bel/join (first entry) seen)))))
```

Compare bytes and report all stale or missing files together. Quote both
paths in the regeneration command for shells that interpret apostrophes
and spaces.

```rbel code=compare
(define-function config/escape (path)
  (if (not path) nil
      (identical? (first path) (first "'")) (append "'\"'\"'" (config/escape (rest path)))
      (bel/join (first path) (config/escape (rest path)))))

(define-function config/stale (outputs)
  (when outputs
    (let (path content) (first outputs)
      (let stale (config/stale (rest outputs))
        (if (rbel/file-matches? path content) stale
            stale (append path ", " stale)
            path)))))
```

Generation stages all files beside their destinations. The host keeps
hard links to originals for rollback if a later rename fails. This
requires hard link support and a single writer. Readers can observe
individual replacements. Both modes reject non-regular files and symlinks.

```rbel code=run
(define-function config/run (document render (optional recovery))
  (unless (or (not rbel/args) (= rbel/args '("--check")))
    (error (append "Usage: rbel " document " [--check]")))
  (let outputs (render)
    (unless (and outputs (list? outputs)) (error "Expected a list of output files"))
    (config/validate outputs nil)
    (if (not rbel/args) (rbel/replace-files outputs)
        (let stale (config/stale outputs)
          (when stale
            (rbel/warn (append "Stale: " stale (list \lf)
                               "Regenerate from the repository root: "
                               (or recovery
                                   (append "'" (config/escape rbel/executable) "' '"
                                           (config/escape document) "'"))))
            (error "Configuration is stale"))))))
```

When [all.rbel.md](all.rbel.md) loads a document, defer its output until
all renderers are ready. Standalone commands run immediately.

```rbel code=document
(define-function config/document (path render)
  (unless (safe config/collect) (config/run path render)))
```
