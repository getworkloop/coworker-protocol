# Stuck Door adventure

This pack is a Dungeons and Dragons style adventure with you, a person, an AI game master, and a software coworker dedicated to dice rolling. The goal is for this to be the simplest pack we can describe and use.

```rbel code pending
(load "!cwp/2027-02/cwp.rbel.md")
```

## Coworkers

All coworkers are treated equally, and only vary in their integrations with adapters.

### Graph owner (You)

You get to play. Pick your character and scenario.

### Team members

Our Gamemaster (or GM) is in charge of executing the game. They will be an AI coworker powered by OpenAI's Codex app server.

Our Roller is our dice roller who can roll various dice to fulfill needs. For this scenario, we're going to have a seed that we can rely on to produce deterministic dice rolls. They will be a software script

```rbel code pending
(defcoworker player "~@/participants/player" "You")
(defcoworker gm "~@/participants/gm" "Gamemaster")
(defcoworker roller "~@/participants/roller" "Roller")

(defaction roll roller
  (input (sides positive-integer))
  (output (face positive-integer)))

(defconversation scene "~@/conversations/stuck-door")

(defmessage attempt scene
  (from player)
  (to gm)
  (text "I push the door open."))

(definvocation door-roll
  (caller gm)
  (action roll)
  (in-reply-to attempt)
  (input (sides 6)))

(defoutcome door-roll-result
  (invocation door-roll)
  (output (face 4)))

(defmessage narration scene
  (from gm)
  (to player)
  (reply-to attempt)
  (based-on door-roll-result)
  (text "The door sticks for a moment, then swings open."))
```

```rbel code
(load "rbel.rbel.md")

(set stuck-door-records nil)

(def stuck-door-trace ()
  stuck-door-records)

(def stuck-door-roll ()
  '4)

(def stuck-door-narrate (face)
  (if (id face '4)
      "The door sticks for a moment, then swings open."
      "The door stays shut."))

(def stuck-door-play (text)
  (if stuck-door-records 'turn-already-played
      (and
        (set stuck-door-face (stuck-door-roll))
        (set stuck-door-narration (stuck-door-narrate stuck-door-face))
        (set stuck-door-records
             (list (list 'message 'attempt 'stuck-door 'player 'gm text)
                   '(invocation door-roll gm roller roll attempt 6)
                   (list 'outcome 'door-roll-result 'roller 'door-roll stuck-door-face)
                   (list 'message 'narration 'stuck-door 'gm 'player
                         'attempt 'door-roll-result stuck-door-narration)))
        stuck-door-narration)))
```
