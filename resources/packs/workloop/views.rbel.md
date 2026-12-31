# Conversation views

The compact view shows only message text. The full view also shows
the conversation title and authors. The author view requests profile
details separately. An unavailable child leaves the relationship
reference with a nil value. A visible picture may itself be nil. Each view lists its controls. The existing
[i2 compiler](../../../projects/teamworkloop/i2/views.rbel.md) derives
the two pinned selections from the published schema at build time.
Both roots resolve `~read-messages` in Workloop. Message rows
inherit that query. The [root compiler](../i2.rbel.md) validates
each plan against the independent history query.

```rbel code
(namespace workloop-views)
(require "pack.rbel.md")
(require "~@/resources/packs/i2.rbel.md")
```

```rbel code bind=views
'((compact ((name compact) (entity ~conversation) (capability ~read-messages)
            (body ((messages (list (row line)))))))
  (line ((name line) (entity ~message) (body ((text text)))))
  (full ((name full) (entity ~conversation) (capability ~read-messages)
         (body ((title heading) (messages (list (row detail)))))))
  (detail ((name detail) (entity ~message)
           (body ((author (related (row author))) (text text)))))
  (author ((name author) (entity ~coworker) (capability ~read-profile)
           (body ((profile (related (row portrait)))))))
  (portrait ((name portrait) (entity ~person)
             (body ((name text) (picture text))))))
```

```rbel code bind=plans
(map '(compact full)
  (function (name)
    (list name (i2/compile--root workloop/publication 'workloop workloop/registry views name))))
```

```rbel code
(export plans)
(export views)
```
