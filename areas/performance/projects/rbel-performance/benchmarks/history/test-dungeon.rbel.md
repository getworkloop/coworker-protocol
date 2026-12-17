# A prior read must not bypass the current grant check

```rbel example=gm-read-grant-rechecked
(do (require "~@/areas/performance/projects/rbel-performance/benchmarks/history/dungeon.rbel.md")
    (history/read history/small 'latest history/n4)
    (try msg (cwr/read--resource-version history/small dungeon-crawler/inbox-ref 'latest nil)
         msg nil))
=> permission-denied
```

Repeated reads of the original version can trigger indexing. A later read
without a grant must fail, and a fresh authorized read must still see the
latest version.

```rbel example=gm-read-grant-after-repeated-version-lookups
(do (require "~@/areas/performance/projects/rbel-performance/benchmarks/history/dungeon.rbel.md")
 (repeat 6 (history/read history/long history/zero history/zero))
 (list (history/read history/long history/zero history/zero)
       (try msg (cwr/read--resource-version history/long dungeon-crawler/inbox-ref 'latest nil) msg nil)
       (history/read history/long 'latest history/n256)))
=> (((items nil)) permission-denied ((items (new))))
```
