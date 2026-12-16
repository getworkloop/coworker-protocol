# Set operations on lists

Two separate assignments can name the same coworker and shift.
Keep the first occurrence, even when another team lists it again.

```rbel example=set-assignment-order
(unique '((sam pm) (dan am) (sam pm)))
=> ((sam pm) (dan am))

(union '((sam pm) (dan am)) '((sam pm) (sam am)))
=> ((sam pm) (dan am) (sam am))
```

An invitation goes to each available coworker once. Keep the roster's
order even when the availability list arrives in a different order.

```rbel example=set-invitation-order
(pipeline '(sam dan alice sam)
  (intersection '(alice dan sam))
  (difference '(dan)))
=> (sam alice)

(subset? '(sam alice sam) '(alice sam))
=> t

(subset? '(sam alice) '(sam))
=> nil
```

An empty list has no members. A list containing `nil` has one.

```rbel example=set-empty-and-nil
(subset? nil nil)
=> t

(subset? '(nil) nil)
=> nil

(intersection '(nil a nil) '(nil))
=> (nil)

(difference '(nil a nil) '(nil))
=> (a)
```
