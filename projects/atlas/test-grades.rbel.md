# Compare the marked passages

Run this file from the repository root. Repeating a mark in a single take
does not establish a preference, and opposing evidence stays visible.

```rbel code=test-atlas
(namespace nil)
(load "grades.rbel.md")
(set takes '("Here" "There" "here"))
(set marks '((0 "0" "4" "Here" 1 "" "Opening")
             (1 "0" "5" "There" 1 "Direct" "Opening")
             (2 "5" "9" "here" -1 "" "Opening")))
(set result (atlas/assess takes marks))
(if (no (= (cddr (first result)) '((0 1) (2)))) (err 'missing-contrast))
(if (no (= (cddr (first (atlas/assess '("Hello" "Hello")
                       '((0 "2" "7" "Hello" -1 "" "Detail") (1 "2" "7" "Hello" -1 "" "Detail")))))
           '((0 1) nil))) (err 'missing-negative-pattern))
(if (atlas/assess '("Here" "Here") (list (first marks) (first marks))) (err 'same-take))
(if (safe (atlas/record-grades takes '((0 "0" "4" "Else" 1 "" "Detail")))) (err 'changed-passage))
```
