# Check Chief’s calendar choices offline

Supply labels in place of Codex replies. Inspect Chief’s child requests
to distinguish a rejected choice from a booking followed by an error.

```rbel code=chief-check
(load "chief.rbel.md")

(def-local check--choices (name choices expected targets (o week office/setup))
  (withs (graph (chief/open--graph (fn (key prompt instructions) (pop choices)) week)
          result (chief/run--request graph)
          requests (caddr (cwr/get--graph-state graph))
          session (cwr/open--session 'local graph 'chief 'chief-ai)
          parent (caddr (get '(schedule--meeting randall "sync") requests))
          children (keep (fn (entry) (mem (car (car entry)) '(check--availability book--meeting))) requests))
    (office/check--result name
      (list result
        (map (rev children)
          (fn (entry)
            (let data (office/read--resource session (caddr entry) '(respond))
              (if (= parent (record/get data 'parent_invocation_ref))
                  (record/get data 'target_ref))))))
      (list expected targets))))

(check--choices 'alice-first '("check-alice" "check-dan" "book-tuesday-10")
  '((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))
  '(alice dan randall-calendar))

(check--choices 'too-early '("book-tuesday-10") '((reason executor-failed)) nil)
(check--choices 'wrong-time '("check-dan" "check-alice" "book-monday-9")
  '((reason executor-failed)) '(dan alice))
(check--choices 'repeat '("check-dan" "check-dan") '((reason executor-failed)) '(dan))
```

Remove Chief’s booking grant before opening a fresh graph. Even with
the right time, Chief can only ask for availability.

```rbel code=chief-without-reserve
(let week
     (record/with office/setup 'grants
       (keep (fn (grant) (no (id (car grant) 'reserve)))
             (record/get office/setup 'grants)))
  (check--choices 'without-reserve '("check-dan" "check-alice" "book-tuesday-10")
    '((reason executor-failed)) '(dan alice) week))
```
