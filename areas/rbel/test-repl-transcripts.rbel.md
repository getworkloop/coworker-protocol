# Saving REPL examples

Submitting the input must save exactly the text shown, including escapes
and indentation. The saved example must still pass when reopened.

```rbel example=quoted-string-output-round-trips-as-a-saved-example
"café \"hi\" \\ path"
=> "café \"hi\" \\ path"
```

Nested records preserve quotes, backslashes and Unicode when saved and reopened.

```rbel example=nested-string-output-round-trips-as-a-saved-example
'((body . "café \"hi\" \\ path") ("reply" . done) (message "nested"))
=> ((body . "café \"hi\" \\ path") ("reply" . done) (message "nested"))
```

Long saved results put the second message on a new indented line.

```rbel example=long-results-indent-records-and-round-trip
'((message attempt "I push the door open.") (message narration "The door sticks for a moment, then swings open."))
=> ((message attempt "I push the door open.")
 (message narration "The door sticks for a moment, then swings open."))
```
