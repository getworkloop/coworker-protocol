# A prior read must not bypass the current grant check

```rbel example=gm-read-grant-rechecked
(do (load "~@/projects/rbel-performance/benchmarks/history/dungeon.rbel.md")
    (history/read history/small 'latest history/n4)
    (eif msg (cwr/read--resource-version history/small dungeon-crawler/inbox-ref 'latest nil)
         msg nil))
=> permission-denied
```
