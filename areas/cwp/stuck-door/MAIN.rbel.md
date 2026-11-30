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

(def stuck-door-conversation ()
  (if stuck-door-records
      '((type . conversation) (ref . ~@/conversations/stuck-door)
        (timeline ~@/messages/attempt ~@/invocations/door-roll
                  ~@/outcomes/door-roll-result ~@/messages/narration))
      '((type . conversation) (ref . ~@/conversations/stuck-door) (timeline))))

(def stuck-door-roll ()
  '4)

(def stuck-door-narrate (face)
  (if (id face '4)
      "The door sticks for a moment, then swings open."
      "The door stays shut."))

(set stuck-door-face (stuck-door-roll))
(set stuck-door-output (list 'output (join 'face stuck-door-face)))
(set stuck-door-outcome
     (join stuck-door-output
           '((invocation . ~@/invocations/door-roll) (type . outcome) (ref . ~@/outcomes/door-roll-result) (id . door-roll-result)
             (status . succeeded))))

(def stuck-door-play (text)
  (if stuck-door-records 'turn-already-played
      (and
        (set stuck-door-narration (stuck-door-narrate stuck-door-face))
        (set stuck-door-attempt
             (join (join 'body text)
                   '((type . message) (ref . ~@/messages/attempt) (id . attempt) (conversation . ~@/conversations/stuck-door)
                     (author . ~@/participants/player) (addressees ~@/participants/gm))))
        (set stuck-door-reply
             (join (join 'body stuck-door-narration)
                   '((based-on . ~@/outcomes/door-roll-result) (reply-to . ~@/messages/attempt)
                     (type . message) (ref . ~@/messages/narration) (id . narration) (conversation . ~@/conversations/stuck-door)
                     (author . ~@/participants/gm) (addressees ~@/participants/player))))
        (set stuck-door-records
             (list stuck-door-attempt
                   '((trigger . ~@/messages/attempt) (type . invocation) (ref . ~@/invocations/door-roll) (id . door-roll) (caller . ~@/participants/gm)
                     (target . ~@/participants/roller) (action . roll)
                     (input (sides . 6)))
                   stuck-door-outcome
                   stuck-door-reply))
        stuck-door-narration)))
```

```rbel code
(def stuck-door-field (key fields)
  (if fields
      (if (id key (car (car fields)))
          (cdr (car fields))
          (stuck-door-field key (cdr fields)))))

(def resolve-ref (ref)
  (if (id ref '~@/conversations/stuck-door) (stuck-door-conversation)
      (id ref '~@/messages/attempt) (car stuck-door-records)
      (id ref '~@/invocations/door-roll) (car (cdr stuck-door-records))
      (id ref '~@/outcomes/door-roll-result) (car (cdr (cdr stuck-door-records)))
      (id ref '~@/messages/narration) (car (cdr (cdr (cdr stuck-door-records))))
      (id ref '~@/participants/player)
        '((type . coworker) (ref . ~@/participants/player) (name . "You"))
      (id ref '~@/participants/gm)
        '((type . coworker) (ref . ~@/participants/gm) (name . "Gamemaster"))
      (id ref '~@/participants/roller)
        '((type . coworker) (ref . ~@/participants/roller) (name . "Roller"))
      nil))
```
