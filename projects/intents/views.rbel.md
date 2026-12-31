# Intent surfaces

Require this file before the application pack. Pass the authorized
projection from [the intent pack](pack.rbel.md). The link follows the
current version. The edit carries the revision that supplied the draft.

```rbel code
(namespace intents)
(bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
(require "~bfds")
(require "~@/projects/intents/pack.rbel.md")

(define-function identity-text (intent)
  (rbel/integer/to-text (third (record/get intent 'ref))))

(define-function status-label (intent)
  (if (= 'open (record/get intent 'status)) "Open" "Satisfied"))

(define-function due-label (intent)
  (let deadline (record/get intent 'deadline)
    (if (= deadline "Not set") "No deadline" (append "Due " deadline))))

(define-component ~intent-card ((intent ~intent))
  (when intent
    (let action (append "open-intent/" (identity-text intent))
      <~bfds/Card `((key ,action) (title "Objective"))>
        <~bfds/Stack '((gap sm))>
          <~bfds/Heading '((variant secondary))>
            (record/get intent 'objective)
          </~bfds/Heading>
          <~bfds/Inline '((gap sm))>
            <~bfds/Badge>(status-label intent)</~bfds/Badge>
            <~bfds/Text>(due-label intent)</~bfds/Text>
          </~bfds/Inline>
          <~bfds/Button `((variant outline) (onClick ,action))>
            "View objective"
          </~bfds/Button>
        </~bfds/Stack>
      </~bfds/Card>)))
(export ~intent-card)

(define-component ~intent-detail ((intent ~intent))
  (when intent
    (with (id (identity-text intent)
           revision (rbel/integer/to-text (record/get intent 'revision))
           save (append "edit-deadline/" id "/" revision))
      <~bfds/Stack `((key ,(append "intent/" id)) (gap md))>
        <~bfds/Button '((variant ghost) (onClick "close-intent"))>
          "Back to conversation"
        </~bfds/Button>
        <~bfds/Heading>(record/get intent 'objective)</~bfds/Heading>
        <~bfds/Badge>(status-label intent)</~bfds/Badge>
        <~bfds/Card '((title "What counts as done"))>
          <~bfds/Text>(record/get intent 'criteria)</~bfds/Text>
        </~bfds/Card>
        (if (record/get intent 'editable)
          <~bfds/Stack '((gap sm))>
            <~bfds/Input `((label "Deadline") (field "deadline")
                           (value ,(record/get intent 'deadline))
                           (revision ,revision) (onSubmit ,save)) />
            <~bfds/Button `((variant primary) (field "deadline")
                            (pendingLabel "Saving…") (onClick ,save))>
              "Save deadline"
            </~bfds/Button>
          </~bfds/Stack>
          <~bfds/Text>(due-label intent)</~bfds/Text>)
      </~bfds/Stack>)))
(export ~intent-detail)
```
