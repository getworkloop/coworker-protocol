# Let Codex play Chief

Who should Chief ask first? Which time should Chief book? In the
[graph walkthrough](graph-walkthrough.rbel.md) we wrote those decisions
into the program. Here Chief sees Randall’s message, the actions available
to Chief and the replies so far. Codex makes one choice at a time.

Loading the walkthrough runs its checks locally. We reuse its definitions
to open a fresh graph. The model never receives the earlier run’s answers.
The calendars still run in memory. No invitation leaves the graph.

## What can Chief do?

For this meeting we offer three calendar actions. Look up each contract
in the graph and check Chief’s grants before showing the action. CWR
checks permission again when Chief makes the request.

```rbel code=chief-menu
(namespace chief)
(load "graph-walkthrough.rbel.md")

(def allowed? (graph target action grants)
  (let contract (cwr/get--action-contract graph target action)
    (and contract (cwr/action-permitted? graph 'chief (record/get contract 'capability) grants))))

(def list--options (graph answers)
  (if (and (get 'dan answers) (get 'alice answers))
      (if (allowed? graph 'randall-calendar 'book--meeting '(reserve))
          (map (dedup (append (record/get answers 'dan) (record/get answers 'alice)))
               (fn (slot) (list (append "book-" (prs slot)) slot))))
      (map (keep (fn (guest)
                   (and (no (get guest answers))
                        (allowed? graph guest 'check--availability '(check))))
                 '(dan alice))
           (fn (guest) (list (append "check-" (prs guest)) guest)))))
```

## Ask a calendar

The model returns a label. Only a label on the current menu can trigger
an action. The program supplies the session, grant and link to Randall’s
request. Each calendar runs under its own grant.

```rbel code=chief-calendar
(def ask--calendar (session parent target action input grants (o reads '(respond)))
  (let (actor graph) (cwr/resolve--session session)
    (withs (route (record/get (record/get (car graph) 'bindings) target)
            execution (record/get (record/get (car graph) 'execution_grants) (list target route))
            work (cwr/request--invocation session target action
                   (record/create 'request_id (prs (list parent target))
                                  'input input 'parent_invocation_ref parent) grants)
            outcome (cwr/run--invocation (cwr/open--session 'local graph target route) work execution)
            data (office/read--resource session outcome reads))
      (if (no (= 200 (record/get data 'status_code))) (err 'calendar-failed))
      (record/get data 'result))))
(export ask--calendar)
```

## Choose the next action

Each lookup removes one guest from the menu. After both replies, Chief
sees every time either guest offered. Chief must pick a time that works
for both. We check the choice before sending it to Randall’s calendar.

```rbel code=chief-decide
(def choose--action (turn session parent message answers)
  (let (actor graph) (cwr/resolve--session session)
    (let options (list--options graph answers)
      (if (no options) (err 'no-calendar-action))
      (withs (prompt (append "Randall: " message
                             " Calendar replies: " (prs answers)
                             " Available actions: " (prs (map options first)))
              label (turn (prs parent) prompt
                      "You are Chief in a simulation. Use no external tools. Choose one available action. Book only a slot listed by both guests. Reply with exactly its label, without quotes or punctuation.")
              choice (record/get options label))
        (if (no choice) (err 'unknown-calendar-action))
        (rbel/write-text (append "Chief chose " label (list \lf)) rbel/stdout)
        (if (and (get 'dan answers) (get 'alice answers))
            (do (if (no (mem choice (common (record/get answers 'dan) (record/get answers 'alice))))
                    (err 'not-a-shared-opening))
                (chief/ask--calendar session parent 'randall-calendar 'book--meeting
                  (record/with office/query 'start choice 'guests '(dan alice)) '(reserve)))
            (let slots (chief/ask--calendar session parent choice 'check--availability office/query '(check))
              (rbel/write-text (append (prs choice) " offered " (prs slots) (list \lf)) rbel/stdout)
              (choose--action turn session parent message (record/with answers choice slots))))))))
```

## Run the request

Chief keeps the same identity and scheduling contract. We add a provider
integration and let Randall request it explicitly. Randall reads the
final answer from CWR after Chief finishes.

```rbel code=chief-run
(def open--graph (turn (o week office/setup))
  (withs (assistant (cwp/define--coworker
                      (record/with office/assistant 'integrations
                        '((chief-repl rbel-session session) (chief-ai model provider))))
          pack (cwp/define--pack
                 (record/with office/pack 'coworkers
                   (map (record/get office/pack 'coworkers)
                        (fn (coworker) (if (id (record/get coworker 'ref) 'chief) assistant coworker)))))
          setup (record/with week 'execution_grants
                  (cons '((chief chief-ai) (respond)) (record/get week 'execution_grants))))
    (cwr/create--graph pack setup
      (list '(rbel-session session nil)
            (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
            (list 'model 'provider
              (fn (session parent action input contract)
                (let source (office/read--resource session (record/get input 'source_message_ref) '(respond))
                  (choose--action turn session parent (record/get source 'text) nil))))))))
(export open--graph)
(def run--request (graph)
  (withs (owner (cwr/open--session 'local graph 'randall 'randall-repl)
          input (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message))
          work (cwr/request--invocation owner 'chief 'schedule--meeting
                 (record/create 'request_id "sync" 'input input 'required_execution_integration_ref 'chief-ai) '(ask))
          outcome (cwr/run--invocation (cwr/open--session 'local graph 'chief 'chief-ai) work '(respond)))
    (record/get (office/read--resource owner outcome '(ask)) 'result)))
(export run--request)
```

## Try it with Codex

In the repository development shell, use a signed-in Codex CLI. This
command sends the fictional request, available labels and simulated
calendar replies to Codex in three separate turns.
Watch the choices as they happen. The last line is the confirmation
Randall can read. A failed turn or invalid choice returns
`((reason executor-failed))` instead.

```rbel code=chief-live
(load "../adapters/codex-model.rbel.md")
(def schedule--meeting ((o model))
  (chief/run--request
    (chief/open--graph (fn (key prompt instructions)
                  (codex-app-server/model-turn key prompt instructions model)))))
(export schedule--meeting)
```

```sh
./coworkers/bin/rbel --eval-with areas/cwr/scenarios/chief.rbel.md '(chief/schedule--meeting "gpt-6.1-terra")'
```

Choose a model available to your account, or use `(chief/schedule--meeting)` for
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
./coworkers/bin/rbel areas/cwr/scenarios/chief-check.rbel.md
```

[Ask Chief before booking](chief-chat.rbel.md) to try a follow-up in
the REPL and see what changes when Chief lacks permission to book.
