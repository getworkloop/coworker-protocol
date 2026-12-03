# Document reader word classification

The bell submission contains 58 words and string literals across 1,016
characters of code. This identifier occurs in the submitted definition.
Time the scan up to the delimiter and the conversion of the scanned word
into a Bel value separately. Both inputs are prepared before timing.

```rbel id=document-word-span example timing=closure calls=25
((rbel-closure (source) (car (rbel/repl-word-span source nil)))
 "dungeon-crawler/conversation-ref ")
=> "dungeon-crawler/conversation-ref"
```

```rbel id=document-word-value example timing=closure calls=25
((rbel-closure (source) (rbel/reader-word-value source))
 "dungeon-crawler/conversation-ref")
=> dungeon-crawler/conversation-ref
```
