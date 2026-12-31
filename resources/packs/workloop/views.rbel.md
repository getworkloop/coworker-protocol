# Conversation views

The compact view shows only message text. The full view also shows
the room title and authors. Each view lists its controls. The existing
[i2 compiler](../../../projects/teamworkloop/i2/views.rbel.md) derives
the two pinned selections from the published schema at build time.

```rbel code
(namespace workloop-views)
(require "pack.rbel.md")
(require "~@/projects/teamworkloop/i2/views.rbel.md")
```

```rbel code bind=views
'((compact ((name compact) (entity ~room)
            (body ((posts (list (row line)))))))
  (line ((name line) (entity ~room-message) (body ((text text)))))
  (full ((name full) (entity ~room)
         (body ((title heading) (posts (list (row detail)))))))
  (detail ((name detail) (entity ~room-message)
           (body ((author person) (text text))))))
```

```rbel code bind=plans
(map '(compact full)
  (function (name)
    (list name (first (i2/compile--view workloop/publication 'workloop views name)))))
```

```rbel code
(export plans)
```
