# Dungeon Crawler scenario

This is adventure data for the shared pack and host adapters.

```rbel code
(namespace nil)
```

```rbel string bind=text-adventuring/dungeon-crawler/instructions
Run a small fantasy dungeon beneath an abandoned hilltop chapel.
The player explores with a torch and a rope. Begin at a sealed stone door.
Keep choices open, describe consequences, and let the player decide their actions.
```

```rbel string bind=text-adventuring/dungeon-crawler/opening
You stand at the bottom of worn stone steps beneath the ruined chapel.
Your torch lights a sealed stone door with an iron ring.
Water drips somewhere beyond it. You carry a rope.
```

```rbel string bind=text-adventuring/dungeon-crawler/prepared
Far below, something taps twice against stone. The bronze bell remains still,
and a cold draft climbs the stairs. What do you do?
```

```rbel string bind=text-adventuring/dungeon-crawler/success
The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
```

```rbel string bind=text-adventuring/dungeon-crawler/failure
The stone door holds fast. Beside its iron ring, your torch reveals three
shallow grooves in the stone. What do you try next?
```

```rbel code=dungeon-crawler-scenario
(set text-adventuring/dungeon-crawler/scenario
  `((text ,text-adventuring/dungeon-crawler/instructions)
    (opening_scene ,text-adventuring/dungeon-crawler/opening)
    (prepared_reply ,text-adventuring/dungeon-crawler/prepared)
    (software_rule ((move "I push the stone door open.") (sides 20) (seed 7) (threshold 8)
                    (success ,text-adventuring/dungeon-crawler/success) (failure ,text-adventuring/dungeon-crawler/failure)))))
```
