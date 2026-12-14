# Check Chief’s calendar choices offline

Supply labels in place of Codex replies. Inspect Chief’s child requests
to distinguish a rejected choice from a booking followed by an error.

```rbel code=chief-check
(namespace nil)
(load "chief.rbel.md")

(def chief/check (name choices expected targets (o week graph-walkthrough/setup))
  (withs (graph (chief/open (fn (key prompt instructions) (pop choices)) week)
          result (chief/run graph)
          requests (caddr (cwr/get--graph-state graph))
          session (cwr/open--session 'local graph 'chief 'chief-ai)
          parent (caddr (get '(schedule--meeting randall "sync") requests))
          children (keep (fn (entry) (mem (car (car entry)) '(check--availability book--meeting))) requests))
    (graph-walkthrough/expect name
      (list result
        (map (rev children)
          (fn (entry)
            (let data (graph-walkthrough/read session (caddr entry) '(respond))
              (if (= parent (record/get data 'parent_invocation_ref))
                  (record/get data 'target_ref))))))
      (list expected targets))))

(chief/check 'alice-first '("check-alice" "check-dan" "book-tuesday-10")
  '((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))
  '(alice dan randall-calendar))

(chief/check 'too-early '("book-tuesday-10") '((reason executor-failed)) nil)
(chief/check 'wrong-time '("check-dan" "check-alice" "book-monday-9")
  '((reason executor-failed)) '(dan alice))
(chief/check 'repeat '("check-dan" "check-dan") '((reason executor-failed)) '(dan))
```

Remove Chief’s booking grant before opening a fresh graph. Even with
the right time, Chief can only ask for availability.

```rbel code=chief-without-reserve
(let week
     (record/with graph-walkthrough/setup 'grants
       (keep (fn (grant) (no (id (car grant) 'reserve)))
             (record/get graph-walkthrough/setup 'grants)))
  (chief/check 'without-reserve '("check-dan" "check-alice" "book-tuesday-10")
    '((reason executor-failed)) '(dan alice) week))
```
