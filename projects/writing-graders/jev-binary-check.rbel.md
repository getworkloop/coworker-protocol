# Check Jev's permitted choices

Run this document from the repository root to check that the response validator
accepts +1 and −1 and rejects the former 0 option. This check needs no API key
and makes no network requests.

```rbel code=check
(load "jev-grader.rbel.md")
(if (no (writing/jev-valid-answer (json/decode "{\"type\":\"choice\",\"choice\":\"plus_one\"}"))) (err 'plus-one-rejected))
(if (no (writing/jev-valid-answer (json/decode "{\"type\":\"choice\",\"choice\":\"minus_one\"}"))) (err 'minus-one-rejected))
(if (writing/jev-valid-answer (json/decode "{\"type\":\"choice\",\"choice\":\"zero\"}")) (err 'zero-accepted))
```
