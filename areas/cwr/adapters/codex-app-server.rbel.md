# Codex app server

OpenAI's [[Codex]] is a CLI app that allows us to use a variety of its pre-built tools to work with a customer's workspace. Because we don't have to maintain its tools, we like to use it generally as our adapter of choice with CWR. Rather than interface with the app server, and build the cwr adapter in the same file, we use this file to describe how we're interacting with the codex app server, while we use other files to describe how we connect cwr to codex.

The adapter exports its [[RBel]] operations under `codex-app-server`. The model adapter and transport checks share the active process through `codex-app-server/server`.

## Start and stop the server

RBel can interface with the outside world using its `subprocess` api, so we'll handle starting and stopping it. We're intentionally limiting scope to one Codex app server.

Try `codex` on PATH first. If the process cannot start, try the CLI bundled with ChatGPT for macOS. Once a process starts, initialization and turn errors stay with that process.

```rbel code=codex-server
(namespace codex-app-server)
(if (not (get (quote codex-app-server/server) globe identical?))
    (set codex-app-server/server nil))

(define-function launch ()
  (try result (subprocess/start nil nil 'inherit "codex" "app-server")
    (or (safe (subprocess/start nil nil 'inherit
                "/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex" "app-server"))
        (error result))
    result))

(define-function start ()
  (if (and codex-app-server/server
           (identical? (quote running) (subprocess/status (first codex-app-server/server))))
      codex-app-server/server
      (do (codex-app-server/stop)
          (set codex-app-server/server (launch)))))

(define-function stop ()
  (if codex-app-server/server
      (let (process from-codex to-codex errors) codex-app-server/server
        (set codex-app-server/server nil)
        (subprocess/kill process t)
        (subprocess/wait process)
        (bel/cls to-codex)
        (bel/cls from-codex)))
  nil)
(export start)
(export stop)
```

Here's a quick example of how to use it... here we're going to start the server, make sure it boots up, exit it immediately saving its exit code, and then validate that the server global is cleared.

```rbel example=start-stop-server
(let server (codex-app-server/start)
  (let process (first server)
    (let status (subprocess/status process)
      (codex-app-server/stop)
      (list status (subprocess/status process) codex-app-server/server))))
=> (running 137 nil)
```

## Calling the app server

Codex's app server is an RPC style server that sends and receives JSONL by default. While we could use a streaming option for latency benefits, for now we're starting with JSONL send and receive so we can get things right, and leave streaming to a future opportunity.

```rbel code=codex-messages
(set message-schema
  (list (json/schema/types/object)
    (json/schema/properties
      (json/schema/property "id" (json/schema/types/string))
      (json/schema/property "method" (json/schema/types/string))
      (json/schema/property "params" (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "capabilities" (json/schema/types/object)
            (json/schema/properties
              (json/schema/property "experimentalApi" (json/schema/types/boolean))))
          (json/schema/property "clientInfo" (json/schema/types/object)
            (json/schema/properties
              (json/schema/property "name" (json/schema/types/string))
              (json/schema/property "version" (json/schema/types/string))))
          (json/schema/property "model" (json/schema/types/string))
          (json/schema/property "threadId" (json/schema/types/string))
          (json/schema/property "turnId" (json/schema/types/string))
          (json/schema/property "input" (json/schema/types/array)
            (json/schema/items (json/schema/types/object)
              (json/schema/properties
                (json/schema/property "type" (json/schema/types/string))
                (json/schema/property "text" (json/schema/types/string))
                (json/schema/property "text_elements" (json/schema/types/array))))))))))

; Responses and notifications have different bodies. The thread and turn
; handlers check the fields they use.
(set response-schema
  (list (json/schema/types/object)))

(set hosted-output nil hosted-input nil)
(define-function use-transport (output input)
  (set hosted-output output hosted-input input))
(export use-transport)
(define-function write-line (line)
  (if hosted-output (hosted-output line)
      (do (rbel/write-text line (third codex-app-server/server))
          (rbel/write-text (list \lf) (third codex-app-server/server)))))
(define-function send (message)
  (codex-app-server/write-line (json/encode message message-schema)))

(define-function receive (deadline)
  (let line (if hosted-input (hosted-input deadline)
                (subprocess/read-line (second codex-app-server/server) deadline))
    (if (identical? line 'timeout) (error 'codex-app-server-timed-out)
        (not line) (error 'codex-app-server-closed)
        (json/decode line response-schema))))

; Use qualified calls so dynamic transport overrides reach every request.
(define-function initialize ((optional experimental))
  (codex-app-server/send
    (list '("id" "initialize") '("method" "initialize")
      (list "params" (bel/cons '("clientInfo" (("name" "rbel") ("version" "0.1.0")))
                           (if experimental '(("capabilities" (("experimentalApi" t)))))))))
  (let response (codex-app-server/receive (rbel/deadline 30))
    (if (or (not (= (record/get response "id") "initialize"))
            (not (record/get response "result")))
        (error 'codex-initialization-failed))
    (codex-app-server/send '(("method" "initialized")))
    response))
(export message-schema)
(export response-schema)
(export send)
(export write-line)
(export receive)
(export initialize)
```

A turn with one declared tool can check its arguments while the host
decodes the event. Only `params.arguments` gets the tool’s schema.
The binding ends with the turn, including when decoding fails.

```rbel code=tool-arguments
(define-function with-tool-schema (schema turn)
  (let previous response-schema
    (set response-schema
      (record/create "type" "object" "properties"
        (record/create "params"
          (record/create "properties" (record/create "arguments" schema)))))
    (try result (turn)
      (do (set response-schema previous) (error result))
      (do (set response-schema previous) result))))
(export with-tool-schema)
```

The message schema describes the fields sent by these examples. Records and
arrays are ordinary RBel lists; the schema distinguishes an empty object from
an empty array.

```rbel example=encode-initialize
(json/encode
  '(("id" "initialize") ("method" "initialize")
    ("params" (("clientInfo" (("name" "rbel") ("version" "0.1.0"))))))
  codex-app-server/message-schema)
=> "{\"id\":\"initialize\",\"method\":\"initialize\",\"params\":{\"clientInfo\":{\"name\":\"rbel\",\"version\":\"0.1.0\"}}}"
```

Here we'll start the server, and run its initialize handshake.

```rbel example=initialize-server
(codex-app-server/start)
(let response (codex-app-server/initialize)
  (list (record/get response "id")
        (not (not (record/get response "result")))))
=> ("initialize" t)
```

## Starting threads

Codex mostly operates through conversation threads. These are typical LLM chats, but formatted especially for enhanced computer usage and information presentation. We use threads for a variety of purposes throughout CWR.

```rbel code=codex-threads
(define-function thread-request (method params)
  (codex-app-server/send
    (list (list "id" method) (list "method" method) (list "params" params)))
  (with (deadline (rbel/deadline 300)
          response (codex-app-server/receive deadline))
    (while (and (record/get response "method")
                (not (record/get response "id")))
      (set response (codex-app-server/receive deadline)))
    (if (or (record/get response "method")
            (not (= (record/get response "id") method))
            (not (record/get response "result")))
        (error 'codex-thread-request-failed))
    (record/get response "result")))

(define-function start-thread ((optional model))
  (thread-request "thread/start"
    (if model (list (list "model" model)))))
(export start-thread)
```

This just shows us successfully creating a thread that we can use. We'll keep
values shared between examples in `codex-app-server/example-state`, an
association list; names used within an example can stay local.

```rbel example=start-thread
(let thread (codex-app-server/start-thread)
  (set codex-app-server/example-state (list (list 'thread thread)))
  (not (not (record/get (record/get thread "thread") "id"))))
=> t
```

## Turn management

Once we have a thread, the next thing is to send a message to it. When we cede control of a turn to Codex, that's "starting a turn", which means Codex will run as long as it likes and then return control to us when its agents decide.

```rbel code=codex-start-turn
(define-function start-turn (thread-id text)
  (codex-app-server/send
    (list '("id" "turn/start") '("method" "turn/start")
      (list "params"
        (list (list "threadId" thread-id)
          (list "input" (list
            (list '("type" "text") (list "text" text)
              '("text_elements" nil))))))))
  "turn/start")
(export start-turn)
```

So this is us starting a turn with Codex.

```rbel example=start-turn
(let thread (record/get (record/get codex-app-server/example-state 'thread) "thread")
  (codex-app-server/start-turn (record/get thread "id") "Hello Codex!"))
=> "turn/start"
```

## Handle events and server requests

Now that we started our thread, it's time to get some completions! This lets us wait for a turn to complete.

```rbel code=codex-await-turn
(define-function await-turn (thread-id request-id)
  (bel/with (turn-id nil completions nil completed nil)
    (while (not completed)
      (let message (codex-app-server/receive nil)
        (bel/with (method (record/get message "method")
               id (record/get message "id")
               params (record/get message "params"))
          (if (and method id)
                (error 'codex-server-request-unhandled)
              (and id (= id request-id))
                (let result (record/get message "result")
                  (set turn-id (record/get
                                 (record/get result "turn") "id"))
                  (if (not turn-id) (error 'codex-turn-start-failed)))
              (and (= method "turn/completed")
                   (= (record/get params "threadId") thread-id))
                (set completions
                     (prepend completions (record/get params "turn"))))))
      (if turn-id
          (set completed
               (first (bel/some (function (turn)
                            (= (record/get turn "id") turn-id))
                          completions)))))
    completed))
(export await-turn)
```

Quick example of the completed turn

```rbel example=await-turn
(let thread (record/get (record/get codex-app-server/example-state 'thread) "thread")
  (let turn (codex-app-server/await-turn (record/get thread "id") "turn/start")
    (record/get turn "status")))
=> "completed"
```

## Interrupt a turn

Sometimes during the middle of a turn, we'll want to interrupt it.

```rbel code=codex-interrupt-turn
(define-function interrupt-turn (thread-id turn-id)
  (codex-app-server/send
    (list '("id" "turn/interrupt") '("method" "turn/interrupt")
      (list "params"
        (list (list "threadId" thread-id) (list "turnId" turn-id)))))
  "turn/interrupt")
(export interrupt-turn)
```

First, we start a turn on our example thread.

```rbel example=interrupt-start-turn
(let thread (record/get
              (record/get codex-app-server/example-state 'thread) "thread")
  (let thread-id (record/get thread "id")
    (codex-app-server/start-turn thread-id
      "Count from 1 to 1000, explaining every number.")))
=> "turn/start"
```

We need the turn ID to interrupt it. The `turn/started` event gives us the ID
and tells us the turn has started. Here we're only starting one turn, so we
can read until that event arrives.

```rbel example=interrupt-wait-for-start
(with (event nil deadline (rbel/deadline 300))
  (while (not (= (record/get event "method") "turn/started"))
    (set event (codex-app-server/receive deadline))
    (if (record/get event "error")
        (err 'codex-turn-start-failed)))
  (set codex-app-server/example-state
    (prepend codex-app-server/example-state (list 'started event)))
  (= (record/get event "method") "turn/started"))
=> t
```

The event contains a turn object with the ID we'll use in the request.

```rbel example=interrupt-get-turn-id
(withs (event (record/get codex-app-server/example-state 'started)
        params (record/get event "params")
        turn (record/get params "turn")
        turn-id (record/get turn "id"))
  (set codex-app-server/example-state
    (prepend codex-app-server/example-state (list 'turn-id turn-id)))
  (not (not turn-id)))
=> t
```

Now we send the interrupt for that thread and turn.

```rbel example=interrupt-send
(withs (thread (record/get
                 (record/get codex-app-server/example-state 'thread) "thread")
        thread-id (record/get thread "id")
        turn-id (record/get codex-app-server/example-state 'turn-id))
  (codex-app-server/interrupt-turn thread-id turn-id))
=> "turn/interrupt"
```

The interrupt response acknowledges the request, and `turn/completed` tells
us the outcome. They can arrive in either order, so we collect both.

```rbel example=interrupt-wait-for-result
(with (response nil completion nil deadline (rbel/deadline 300))
  (while (or (not response) (not completion))
    (let message (codex-app-server/receive deadline)
      (if (and (not (record/get message "method"))
               (= (record/get message "id") "turn/interrupt"))
          (set response message))
      (if (= (record/get message "method") "turn/completed")
          (set completion message))))
  (set codex-app-server/example-state
    (prepend (prepend codex-app-server/example-state (list 'completion completion))
      (list 'response response)))
  (not (not response)))
=> t
```

The response should contain a result, and the completion should refer to our
turn. We can then read the turn's status.

```rbel example=interrupt-result
(withs (response (record/get codex-app-server/example-state 'response)
        completion (record/get codex-app-server/example-state 'completion)
        params (record/get completion "params")
        turn (record/get params "turn")
        thread (record/get
                 (record/get codex-app-server/example-state 'thread) "thread")
        thread-id (record/get thread "id")
        turn-id (record/get codex-app-server/example-state 'turn-id))
  (if (not (record/get response "result"))
      (err 'codex-turn-interrupt-failed))
  (if (or (not (= (record/get params "threadId") thread-id))
          (not (= (record/get turn "id") turn-id)))
      (err 'codex-turn-id-mismatch))
  (record/get turn "status"))
=> "interrupted"
```

The turn could finish before the interrupt arrives; in that case the request
can fail because there is no longer an active turn to interrupt.

## Resume a thread

```rbel code=codex-resume-thread
(define-function resume-thread (thread-id)
  (thread-request "thread/resume"
    (list (list "threadId" thread-id))))
(export resume-thread)
```
