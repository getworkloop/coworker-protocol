# Review coworker

## How to review {#rbel prose=instructions}

Read the change and its tests.

```bel paragraph
(paragraph (review-guidance))
```

## Program

```rbel code
(def review-prompt (input) (render-prose (review-instructions)))
(def review-instructions () (find-section (document) 'instructions))
(def review-guidance () "Explain what the author can do next.")
```

```rbel example=named-section
(car (cdr (review-instructions)))
=>
instructions
```

```rbel example=prompt-text
(review-prompt nil)
=>
"Read the change and its tests.

Explain what the author can do next."
```
