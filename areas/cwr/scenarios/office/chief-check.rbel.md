# Check Chief’s calendar choices offline

Supply labels in place of Codex replies. Inspect Chief’s child requests
to distinguish a rejected choice from a booking followed by an error.

```rbel code=chief-check
(require "chief.rbel.md")

(define-function check--choices (name choices expected targets (optional week scenarios/office/setup))
  (with (graph (scenarios/office/create--chief-graph (function (key prompt instructions) (bel/pop choices)) week)
          result (scenarios/office/run--scheduling-request graph)
          requests (third (cwr/get--graph-state graph))
          chief-session (cwr/open--session graph 'chief 'chief-ai)
          parent (third (get '(schedule--meeting randall "sync") requests))
          children (filter requests (function (entry) (contains? '(check--availability book--meeting) (first (first entry))))))
    (scenarios/office/check--result name
      (list result
        (map (reverse children)
          (function (entry)
            (let data (cwr/read--resource chief-session (third entry))
              (if (= parent (record/get data 'parent_invocation_ref))
                  (record/get data 'target_ref))))))
      (list expected targets))))

(check--choices 'chief-checks-alice-first-and-books '("check-alice" "check-dan" "book-tuesday-10")
  '((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))
  '(alice dan randall-calendar))

(check--choices 'chief-cannot-book-before-both-checks '("book-tuesday-10") '((reason executor-failed)) nil)
(check--choices 'chief-rejects-a-time-only-dan-offered '("check-dan" "check-alice" "book-monday-9")
  '((reason executor-failed)) '(dan alice))
(check--choices 'chief-stops-after-a-repeated-lookup '("check-dan" "check-dan") '((reason executor-failed)) '(dan))
```

Remove Chief’s booking grant before opening a fresh graph. Even with
the right time, Chief can only ask for availability.

```rbel code=chief-without-reserve
(let week
     (record/with scenarios/office/setup 'grants
       (filter (record/get scenarios/office/setup 'grants)
             (function (grant) (not (identical? (first grant) 'reserve)))))
  (check--choices 'chief-cannot-book-without-permission '("check-dan" "check-alice" "book-tuesday-10")
    '((reason executor-failed)) '(dan alice) week))
```
