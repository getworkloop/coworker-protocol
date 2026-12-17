# Where should we meet?

Each slot represents a full half hour. The host supplies a simulated
week with two offices. A room lists its office, name, seats, free slots
and equipment. The three calendars below belong to the attendees.
They are distinct from the people who will answer Chief.

```rbel code=room-inventory
(namespace scenarios)
(require "scheduler.rbel.md")
(set office/rooms
  '((north cedar 4 (tuesday-10) whiteboard)
    (north maple 4 (tuesday-10) screen)
    (south oak 6 (tuesday-10 friday-3) screen)
    (north booth 2 (tuesday-10) screen)
    (north lounge 6 (monday-9) whiteboard)))
(export office/rooms)
(set office/calendars
  '((randall (tuesday-10 friday-3))
    (dan-person (monday-9 tuesday-10 friday-3))
    (alice-person (tuesday-10 friday-3))))
(export office/calendars)
```

Facilities keeps the expected starting points, walking limits and opt-ins
in a resource readable only by Facilities. The directed paths below give
minutes from each starting point through a hallway to the rooms.
A missing starting point or an unreachable room leaves the option unranked.

```rbel code=private-routes
(set office/floor-plan
  '((routes ((west ((hall 1))) (east ((hall 1))) (upstairs ((landing 2)))
            (hall ((cedar 0) (maple 3) (oak 7)))
            (landing ((maple 2) (cedar 6) (oak 3)))
            (south-lobby ((oak 1)))))
    (locations ((tuesday-10 ((randall west) (dan-person east) (alice-person upstairs)))
                (friday-3 ((randall south-lobby) (dan-person south-lobby)))))
    (virtual ((alice-person (t 5))))))
(export office/floor-plan)
(define-function walk (routes start room (optional seen))
  (if (not start) nil (contains? seen start) nil (identical? start room) 0
      (let costs (map (record/get routes start)
                   (function ((next minutes))
                     (let rest (walk routes next room (prepend seen start))
                       (if rest (+ minutes rest)))))
        (first (sort (filter costs (function (cost) cost)) <)))))

(define-function office/offer--virtual (minutes preference)
  (and minutes (first preference) (> minutes (second preference))))
(export office/offer--virtual)
(define-function assess--room (plan people slot office room equipment)
  (with (starts (record/get (record/get plan 'locations) slot)
          walks (map people (function (person)
                  (list person (walk (record/get plan 'routes) (record/get starts person) room))))
          times (map walks second)
          option (record/create 'office office 'room room 'slot slot 'equipment equipment))
    (if (all? times (function (time) time))
        (record/with option 'longest (first (sort times >)) 'total (apply + times)
          'virtual (map (filter walks (function ((person minutes))
                                (scenarios/office/offer--virtual minutes
                                  (record/get (record/get plan 'virtual) person)))) first))
        (record/with option 'missing 'walking-information))))

(define-function office/assess--rooms (plan calendars rooms)
  (apply append
    (map rooms (function ((office room seats slots equipment))
      (if (>= seats (length calendars))
          (map (filter slots (function (slot) (all? calendars (function ((person free)) (contains? free slot)))))
            (function (slot) (assess--room plan (map calendars first) slot office room equipment))))))))
(export office/assess--rooms)
```

## Scheduler ranks the in-person options

Minimize the longest walk. When two rooms tie, minimize total walking
time. Keep virtual suggestions in a separate list. An opt-in permits
a suggestion and leaves the decision to the attendee.

```rbel code=rank-rooms
(define-function closer? (a b)
  (bel/with (x (record/get a 'longest) y (record/get b 'longest))
    (if (= x y) (< (record/get a 'total) (record/get b 'total)) (< x y))))

(define-function office/rank--rooms (options)
  (let ranked (sort (filter options (function (x) (record/get x 'longest))) closer?)
    (record/create
      'ranked (map ranked (function (x)
                (record/create 'office (record/get x 'office) 'room (record/get x 'room)
                  'slot (record/get x 'slot) 'longest (record/get x 'longest)
                  'total (record/get x 'total) 'equipment (record/get x 'equipment))))
      'hybrid (map (filter ranked (function (x) (record/get x 'virtual)))
                (function (x) (record/create 'office (record/get x 'office) 'room (record/get x 'room)
                          'slot (record/get x 'slot) 'may_join_virtually (record/get x 'virtual))))
      'unranked (filter options (function (x) (record/get x 'missing))))))
(export office/rank--rooms)
```

[Ask everyone once](rooms.rbel.md) to see how Chief uses the list.
