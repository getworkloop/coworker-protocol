# Review guidance

The coworker imports the instructions below when it prepares a review prompt.

```rbel string=review-guidance
Read the change and its tests.
Explain what the author can do next.
```

```rbel code
(export review-guidance review-prompt)
```

The coworker calls this function to get its prompt.

```rbel code=review-prompt
(fn (input) review-guidance)
```

The prompt receives these two lines, including the line break between them.

```rbel example=review-prompt-text
(review-prompt nil)
=>
"Read the change and its tests.
Explain what the author can do next."
```

An empty prompt would leave the reviewer without instructions.

```rbel example
review-guidance
!>
""
```
