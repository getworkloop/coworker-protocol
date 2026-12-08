# Active voice grade samples

Each sample contains independent prose clauses whose voice is straightforward
to identify. The expected grades are human labels, kept separate from model
input. The distinction between minority and barely any is illustrated here
by two out of five versus one out of six; it does not define a universal
percentage cutoff.

```rbel code=samples
(set writing/voice-samples
  '((3 "The team wrote the guide. The editor checked the copy." "2 of 2 clauses are active")
    (2 "The team wrote the guide. The editor checked the copy. The designer added a cover. The guide was published by the team." "3 of 4 clauses are active")
    (1 "The team wrote the guide. The guide was published by the editor." "1 of 2 clauses is active")
    (-1 "The team wrote the guide. The editor checked the copy. The cover was designed by Mira. The illustrations were drawn by Lee. The guide was published by the team." "2 of 5 clauses are active")
    (-2 "The team wrote the guide. The copy was checked by the editor. The cover was designed by Mira. The illustrations were drawn by Lee. The layout was reviewed by Sam. The guide was published by the team." "1 of 6 clauses is active")
    (-3 "The guide was written by the team. The copy was checked by the editor." "0 of 2 clauses are active")))
```
