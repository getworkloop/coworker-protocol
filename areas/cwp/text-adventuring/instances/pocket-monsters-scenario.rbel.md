# Pocket Monsters scenario

This is adventure data for the shared pack and host adapters.

```rbel code
(namespace nil)
```

```rbel string bind=text-adventuring/pocket-monsters/instructions
For this game, we want to play Pocket Monsters, a pokemon inspired game where you can live out pokemon but as a real person.
```

```rbel string bind=text-adventuring/pocket-monsters/opening
The player is at the edge of a sunny meadow, with no monster companions yet. Something small rustles in the tall grass. A narrow trail leads toward a ruined watchtower. The adventure is waiting for the player's first move.
```

```rbel string bind=text-adventuring/pocket-monsters/prepared
Your companion stops at the foot of the ruined watchtower. Fresh tracks lead around the fallen doorway, and a faint light flickers in an upstairs window. What do you do?
```

```rbel string bind=text-adventuring/pocket-monsters/success
The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower.
```

```rbel string bind=text-adventuring/pocket-monsters/failure
The creature sniffs the berry, then retreats into the grass. You can wait quietly or follow the trail toward the ruined watchtower.
```

```rbel code=pocket-monsters-scenario
(set text-adventuring/pocket-monsters/scenario
  `((text ,text-adventuring/pocket-monsters/instructions)
    (opening_scene ,text-adventuring/pocket-monsters/opening)
    (prepared_reply ,text-adventuring/pocket-monsters/prepared)
    (software_rule ((move "I step into the tall grass, crouch down, and offer the creature a berry.") (sides 20) (seed 7) (threshold 8)
                    (success ,text-adventuring/pocket-monsters/success) (failure ,text-adventuring/pocket-monsters/failure)))))
```
