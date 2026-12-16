# coworkerprotocol.org

Edit this document, then run `tmp/rbel site/site.rbel.md` from the repository
root and commit site.json with it. CI checks it with `rbel config/all.rbel.md --check`.
The renderer reads the generated JSON, so publishing needs no native RBel CLI.

## Pages

Rows are in menu order. Each gives the route, page title, menu label and
repository source. Runnable documents also name a set of dependencies and
may supply an editable expression followed by instructions and a follow-up
experiment in Markdown. Use `self` for a standalone page. The page itself
is always included.

```rbel code=pages
(namespace nil)
(set site/generator (require "~@/config/generate.rbel.md"))
(set site/pages
  '(("/" "The protocol for running an autonomous organization" "Overview" "site/home.html")
    ("framework" "Coworker Protocol" "Communication framework" "site/framework.md")
    ("explore-rbel" "Explore RBel" "Explore RBel" "site/explore-rbel.rbel.md" "self" "(type 42)" "What type is the number 42? Choose **Run** to ask RBel. The first run can take a minute." "Try `(type nil)` next. You can edit the expression and run it again.")
    ("introduction" "Introduction" "Introduction" "README.md")
    ("company" "Building a Coworker Protocol pack" "Build a company pack" "company.rbel.md"
      "self" "company/ledger"
      "Choose **Run** to run the company in this browser. The first run can take a few minutes. The ledger should show two refunds, $125 and $100, newest first."
      "Try `(company/refund-needs-approval? 100)`, then change the amount to `101`. In RBel, `nil` means no and `t` means yes.")
    ("office" "The Office" "Booking walkthrough" "areas/cwr/scenarios/office/delegation.rbel.md"
      "protocol" "scenarios/office/tuesday-meeting"
      "Inspect the proposed meeting, then edit the expression and run it again.")
    ("rbel" "RBel" "RBel language" "areas/rbel/rbel.rbel.md" "language")
    ("cwp" "CWP" "CWP framework" "areas/cwp/cwp.rbel.md" "protocol")
    ("cwr" "CWR" "CWR runtime" "areas/cwr/runtime.rbel.md" "protocol")))
```

## Browser sources

These are the files a page REPL can load from the repository root.
Share the same snapshot across the protocol walkthroughs.

```rbel code=sources
(define-function site/documents (names)
  (map names (function (name) (append "areas/" name ".rbel.md"))))

(set site/protocol
  (site/documents
    '("cwp/cwp" "cwp/declarations" "cwp/pack-composition" "cwr/runtime"
      "cwr/adapters/software" "cwr/adapters/codex-model" "cwr/adapters/codex-app-server"
      "cwr/scenarios/office/pack" "cwr/scenarios/office/chief"
      "cwr/scenarios/office/scheduler" "cwr/scenarios/office/delegation")))
(set site/language
  (site/documents
    '("rbel/rbel" "rbel/bel" "rbel/stdlib" "rbel/subprocess"
      "rbel/stdlib/json/json" "rbel/stdlib/json/schema" "rbel/stdlib/yaml")))
```

## Publication

Publish the complete build under infra/cloudflare/public. Copy each asset
from its path under site/ to the given public path. The renderer also emits
the pages, source downloads and REPL bundles. Required files are release
checks, not a list of files to copy into production.

```rbel code=publish
(set site/assets
  '(("cwp.svg" "cwp.svg")
    ("node_modules/@fontsource-variable/recursive/files/recursive-latin-full-normal.woff2" "recursive.woff2")
    ("node_modules/@fontsource-variable/recursive/LICENSE" "recursive-license.txt")
    ("node_modules/@fontsource-variable/source-serif-4/files/source-serif-4-latin-standard-normal.woff2" "serif-normal.woff2")
    ("node_modules/@fontsource-variable/source-serif-4/files/source-serif-4-latin-standard-italic.woff2" "serif-italic.woff2")
    ("node_modules/@fontsource-variable/source-serif-4/LICENSE" "serif-license.txt")))
(set site/settings
  (list (list "pages" site/pages)
        (list "assets" site/assets)
        (list "protocol" site/protocol)
        (list "language" site/language)
        (list "styles" '("style.css" "tools/style.css"))
        (list "scripts" '("tools/main.ts" "tools/repl-worker.ts"))
        (list "introduction" "introduction")
        (list "walkthrough" "office")
        (list "errorPage" "site/404.html")
        (list "diagram" "diagram.svg")
        (list "missing" "Page missing")
        (list "required" '("index.html" "company/index.html" "office/index.html" "404.html" "_rbel/rbel.wasm" "revision.txt"))))
```

## Generate or check

```rbel code=output
(define-function site/property (entry)
  (let (name value) entry
    (let text (std/json/schema/types/string)
      (if (string? value) (std/json/schema/property name text)
          (string? (first value))
            (std/json/schema/property name (std/json/schema/types/array) (std/json/schema/items text))
          (std/json/schema/property name (std/json/schema/types/array)
            (std/json/schema/items (std/json/schema/types/array) (std/json/schema/items text)))))))

(define-function site/check-pages (pages seen)
  (when pages
    (let page (first pages)
      (unless (bel/in (length page) 4 5 6 7 8) (error "Expected a route, title, label, source and optional bundle and example"))
      (when (contains? seen (first page)) (error (append "Duplicate route: " (first page))))
      (site/check-pages (rest pages) (bel/join (first page) seen)))))

(define-function site/outputs ()
  (site/check-pages site/pages nil)
  (let schema (list (std/json/schema/types/object)
                     (apply std/json/schema/properties (map site/settings site/property)))
    (list (list "site/site.json" (append (std/json/encode site/settings schema) (list \lf))))))

(set site/result (config/document "site/site.rbel.md" site/outputs))
```
