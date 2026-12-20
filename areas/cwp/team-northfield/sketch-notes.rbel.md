# Team Northfield design sketches

The first sketch asks how to trace a reply back to the action that
produced it. The second asks who can approve a change to a booking.
The [example pack](MAIN.rbel.md) lists the proposed participants.

## First CWP proof — Text Adventuring

One player tells the game master, “I push the door open.” The game master invokes the dice-roller coworker in response to that message. The roller returns a fixed result of 4. The game master replies in the same conversation, “The door sticks for a moment, then swings open.”

The proof passes when the game master’s reply links back to the player’s message and to the roller’s outcome, and that outcome links to the invocation that produced it. The fixed roll makes the exchange repeatable.

## Self-serve trial launch

Morgan owns the launch of a self-serve trial for Northfield’s existing B2B product. Pat makes the go/no-go call. Morgan and Pat already have a two-person room booked for their launch discussion.

- **Morgan:** “Pat, I’d like to use our meeting to review whether we’re ready to launch the self-serve trial.”
- **Pat:** “Let’s bring Bob in. We’ll need the launch messaging and social plan.”
- **Bob:** “Can we bring Alice in too? The announcement depends on the signup flow, SEO, and paid-search tracking being ready.”
- **Chief of Staff:** “Sounds like we’re going to need a larger conference room… checking availability.”
- **Chief of Staff:** “Room 4 is available at the same time and seats all four of you.”
- **Pat:** “Actually, let’s get a larger one so we can host customers too. We need room for eight.”
- **Chief of Staff:** “Room 6 is available at the same time and seats eight. Pat, can you approve moving the booking to Room 6?”
- **Pat:** “Approved. Please book Room 6 for the same time.”
- **Chief of Staff:** “Room 6 is confirmed, and I’ve updated the Google Calendar invite. The meeting time is the same.”

Chief of Staff checks availability through get-a-room. The customer-sized room requires Pat’s approval for the specific room and time. Chief of Staff changes the calendar invite after get-a-room confirms the booking. The policy and grant mechanics are open for later design.

```rbel code pending

(set cwp/northfield-team-booking 'cwp://office.northfield.example/meetings/team/booking
     cwp/northfield-other-booking 'cwp://office.northfield.example/meetings/other/booking
     cwp/northfield-team-event 'cwp://office.northfield.example/meetings/team/calendar-event
     cwp/northfield-graph-ref '~@/meetings/team/booking
     cwp/northfield-bound-ref '~meetings/team/booking
     cwp/northfield-other-ref '~meetings/other/booking)

(def cwp/get--northfield-booking-address (ref)
  (if (or (id ref cwp/northfield-graph-ref) (id ref cwp/northfield-bound-ref)) cwp/northfield-team-booking
      (id ref cwp/northfield-other-ref) cwp/northfield-other-booking
      nil))
```

```rbel example=equivalent-refs pending
(id (cwp/get--northfield-booking-address cwp/northfield-graph-ref) cwp/northfield-team-booking)
=> t

(id (cwp/get--northfield-booking-address cwp/northfield-bound-ref) cwp/northfield-team-booking)
=> t
```

```rbel code pending
(set cwp/northfield-request (list 'meeting-room-change cwp/northfield-morgan cwp/northfield-chief-of-staff
                   (list cwp/northfield-morgan cwp/northfield-bob cwp/northfield-alice) "Room 3" "Room 4"))
(set cwp/northfield-booking-permission (list cwp/northfield-get-a-room 'change-room cwp/northfield-team-booking)
     cwp/northfield-calendar-permission (list cwp/northfield-google-calendar 'update-location cwp/northfield-team-event))
(set cwp/northfield-grant (list 'meeting-room-grant cwp/northfield-morgan (car cwp/northfield-request) cwp/northfield-chief-of-staff
                 cwp/northfield-booking-permission cwp/northfield-calendar-permission))

(def cwp/northfield-booking-allowed? (granted-target target)
  (and target (id granted-target target)))
```

```rbel code pending
(set cwp/northfield-team-change (list 'change-team (car cwp/northfield-request) cwp/northfield-chief-of-staff
                       cwp/northfield-get-a-room 'change-room cwp/northfield-graph-ref))
(set cwp/northfield-bound-change (list 'change-bound (car cwp/northfield-request) cwp/northfield-chief-of-staff
                        cwp/northfield-get-a-room 'change-room cwp/northfield-bound-ref))
(set cwp/northfield-other-change (list 'change-other (car cwp/northfield-request) cwp/northfield-chief-of-staff
                        cwp/northfield-get-a-room 'change-room cwp/northfield-other-ref))
(set cwp/northfield-calendar-update (list 'update-team-event (car cwp/northfield-request) cwp/northfield-chief-of-staff
                           cwp/northfield-google-calendar 'update-location cwp/northfield-team-event))

(set cwp/northfield-team-allowed (cwp/northfield-booking-allowed? cwp/northfield-team-booking (cwp/get--northfield-booking-address cwp/northfield-graph-ref)))
(set cwp/northfield-bound-allowed (cwp/northfield-booking-allowed? cwp/northfield-team-booking (cwp/get--northfield-booking-address cwp/northfield-bound-ref)))
(set cwp/northfield-other-allowed (cwp/northfield-booking-allowed? cwp/northfield-team-booking (cwp/get--northfield-booking-address cwp/northfield-other-ref)))

(def cwp/create--northfield-booking-outcome (invocation-id allowed)
  (if allowed
      (list invocation-id (car cwp/northfield-grant) '(booked "Room 4"))
      (list invocation-id (car cwp/northfield-grant) '(denied outside-grant))))

(def cwp/create--northfield-calendar-outcome (booking-confirmed)
  (if booking-confirmed
      (list (car cwp/northfield-calendar-update) (car cwp/northfield-grant) '(location-updated "Room 4"))
      nil))
```

```rbel example=room-change-outcomes pending
(cwp/create--northfield-booking-outcome (car cwp/northfield-team-change) cwp/northfield-team-allowed)
=> (change-team meeting-room-grant (booked "Room 4"))

(cwp/create--northfield-booking-outcome (car cwp/northfield-bound-change) cwp/northfield-bound-allowed)
=> (change-bound meeting-room-grant (booked "Room 4"))

(cwp/create--northfield-booking-outcome (car cwp/northfield-other-change) cwp/northfield-other-allowed)
=> (change-other meeting-room-grant (denied outside-grant))

(cwp/create--northfield-calendar-outcome cwp/northfield-team-allowed)
=> (update-team-event meeting-room-grant (location-updated "Room 4"))

(cwp/create--northfield-calendar-outcome cwp/northfield-other-allowed)
=> nil
```
