# Let Codex play Chief

Who should Chief ask first? Which time should Chief book? In the
[graph walkthrough](graph-walkthrough.rbel.md) we wrote those decisions
into the program. Here Chief sees Randall’s message, the actions available
to Chief and the replies so far. Codex makes one choice at a time.

Chief loads the [office definitions](pack.rbel.md) and opens a fresh
graph. The walkthrough runs its own checks separately.
The calendars still run in memory. No invitation leaves the graph.

## What can Chief do?

For this meeting we offer three calendar actions. Look up each contract
in the graph and check Chief’s grants before showing the action. CWR
checks permission again when Chief makes the request.

```rbel code=chief-menu
(namespace scenarios)
(require "pack.rbel.md")

(define-function allowed? (graph target action grants)
  (let contract (cwr/get--action-contract graph target action)
    (and contract (cwr/action-permitted? graph 'chief (record/get contract 'capability) grants))))

(define-function list--options (graph answers)
  (if (and (get 'dan answers) (get 'alice answers))
      (if (allowed? graph 'randall-calendar 'book--meeting '(reserve))
          (map (unique (append (record/get answers 'dan) (record/get answers 'alice)))
               (function (slot) (list (append "book-" (to-text slot)) slot))))
      (map (filter '(dan alice)
                 (function (guest)
                   (and (not (get guest answers))
                        (allowed? graph guest 'check--availability '(check)))))
           (function (guest) (list (append "check-" (to-text guest)) guest)))))
```

## Ask a calendar

The model returns a label. Only a label on the current menu can trigger
an action. The program supplies the session, grant and link to Randall’s
request. Each calendar runs under its own grant.

```rbel code=chief-calendar
(define-function office/invoke--calendar-action (session parent target action input grants)
  (let (actor graph) (cwr/resolve--session session)
    (with (integration (record/get (record/get (first graph) 'bindings) target)
            execution-grants (record/get (record/get (first graph) 'execution_grants) (list target integration))
            work (cwr/request--invocation session target action
                   (record/create 'request_id (to-text (list parent target))
                                  'input input 'parent_invocation_ref parent) grants)
            outcome (cwr/run--invocation (cwr/open--session graph target) work execution-grants)
            data (cwr/read--resource session outcome))
      (if (not (= 200 (record/get data 'status_code))) (error 'calendar-failed))
      (record/get data 'result))))
(export office/invoke--calendar-action)
```

## Choose the next action

Each lookup removes one guest from the menu. After both replies, Chief
sees every time either guest offered. Chief must pick a time that works
for both. We check the choice before sending it to Randall’s calendar.

```rbel code=chief-decide
(define-function choose--action (turn session parent message answers)
  (let (actor graph) (cwr/resolve--session session)
    (let options (list--options graph answers)
      (if (not options) (error 'no-calendar-action))
      (with (prompt (append "Randall: " message
                             " Calendar replies: " (to-text answers)
                             " Available actions: " (to-text (map options first)))
              label (turn (to-text parent) prompt
                      "You are Chief in a simulation. Use no external tools. Choose one available action. Book only a slot listed by both guests. Reply with exactly its label, without quotes or punctuation.")
              choice (record/get options label))
        (if (not choice) (error 'unknown-calendar-action))
        (rbel/write-text (append "Chief chose " label (list \lf)) rbel/stdout)
        (if (and (get 'dan answers) (get 'alice answers))
            (do (if (not (contains? (bel/common (record/get answers 'dan) (record/get answers 'alice)) choice))
                    (error 'not-a-shared-opening))
                (scenarios/office/invoke--calendar-action session parent 'randall-calendar 'book--meeting
                  (record/with scenarios/office/availability-query 'start choice 'guests '(dan alice)) '(reserve)))
            (let slots (scenarios/office/invoke--calendar-action session parent choice 'check--availability scenarios/office/availability-query '(check))
              (rbel/write-text (append (to-text choice) " offered " (to-text slots) (list \lf)) rbel/stdout)
              (choose--action turn session parent message (record/with answers choice slots))))))))
```

## Run the request

Chief keeps the same identity and scheduling contract. We add a provider
integration and let Randall request it explicitly. Randall reads the
final answer from CWR after Chief finishes.

```rbel code=chief-run
(define-function office/create--chief-graph (turn (optional week scenarios/office/setup))
  (with (assistant (cwp/define--coworker
                      (record/with scenarios/office/chief 'integrations
                        '((chief-repl rbel-session session) (chief-ai model provider))))
          pack (cwp/define--pack
                 (record/with scenarios/office/pack 'coworkers
                   (map (record/get scenarios/office/pack 'coworkers)
                        (function (coworker) (if (identical? (record/get coworker 'ref) 'chief) assistant coworker)))))
          setup (record/with week 'execution_grants
                  (prepend (record/get week 'execution_grants) '((chief chief-ai) (respond)))))
    (cwr/create--graph pack 'randall setup
      (list '(rbel-session session nil)
            (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
            (list 'model 'provider
              (function (session parent action input contract)
                (let source (cwr/read--resource session (record/get input 'source_message_ref))
                  (choose--action turn session parent (record/get source 'text) nil))))))))
(export office/create--chief-graph)
(define-function office/run--scheduling-request (graph)
  (with (randall-session (cwr/open--session graph 'randall)
          input (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message))
          work (cwr/request--invocation randall-session 'chief 'schedule--meeting
                 (record/create 'request_id "sync" 'input input 'required_execution_integration_ref 'chief-ai) '(ask))
          outcome (cwr/run--invocation (cwr/open--session graph 'chief 'chief-ai) work '(respond)))
    (record/get (cwr/read--resource randall-session outcome) 'result)))
(export office/run--scheduling-request)
```

## Try it with Codex

In the repository development shell, use a signed-in Codex CLI. This
command sends the fictional request, available labels and simulated
calendar replies to Codex in three separate turns.
Watch the choices as they happen. The last line is the confirmation
Randall can read. A failed turn or invalid choice returns
`((reason executor-failed))` instead.

```rbel code=chief-live
(require "~@/areas/cwr/adapters/codex-model.rbel.md")
(define-function office/schedule--meeting ((optional model))
  (scenarios/office/run--scheduling-request
    (scenarios/office/create--chief-graph (function (key prompt instructions)
                  (codex-app-server/model-turn key prompt instructions model)))))
(export office/schedule--meeting)
```

```sh
./coworkers/bin/rbel --eval-with areas/cwr/scenarios/office/chief.rbel.md '(scenarios/office/schedule--meeting "gpt-6.1-terra")'
```

Choose a model available to your account, or use `(scenarios/office/schedule--meeting)` for
the CLI default. Either guest can go first. Look for the one time both
guests offered in Randall’s confirmation.

```text
Chief chose check-dan
dan offered (monday-9 tuesday-10)
Chief chose check-alice
alice offered (tuesday-10 friday-3)
Chief chose book-tuesday-10
((minutes 30) (week next) (start tuesday-10) (guests (dan alice)))
```

To try the [offline checks](chief-check.rbel.md) without contacting Codex,
run the following command. They also show what happens when Chief tries
to book too early, picks a time only Dan offered, repeats a lookup or lacks booking permission.

```sh
./coworkers/bin/rbel areas/cwr/scenarios/office/chief-check.rbel.md
```

[Ask Chief before booking](chief-chat.rbel.md) to try a follow-up in
the REPL and see what changes when Chief lacks permission to book.
