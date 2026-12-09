# Codex app server

OpenAI's [[Codex]] is a CLI app that allows us to use a variety of its pre-built tools to work with a customer's workspace. Because we don't have to maintain its tools, we like to use it generally as our adapter of choice with CWR. Rather than interface with the app server, and build the cwr adapter in the same file, we use this file to describe how we're interacting with the codex app server, while we use other files to describe how we connect cwr to codex.

In this file, we'll mostly focus on how [[RBel]] interacts with Codex. For this file, we'll use `codex-app-server` as our global variable prefix.

## Start and stop the server

RBel can interface with the outside world using its `subprocess` api, so we'll handle starting and stopping it. We're intentionally limiting scope to one Codex app server.


```rbel code=codex-server
(if (no (get (quote codex-app-server/server) globe id))
    (set codex-app-server/server nil))

(def codex-app-server/start ()
  (if (and codex-app-server/server
           (id (quote running) (subprocess/status (car codex-app-server/server))))
      codex-app-server/server
      (do (codex-app-server/stop)
          (set codex-app-server/server
               (subprocess/start nil nil (quote inherit) "codex" "app-server")))))

(def codex-app-server/stop ()
  (if codex-app-server/server
      (let (process from-codex to-codex errors) codex-app-server/server
        (set codex-app-server/server nil)
        (subprocess/kill process t)
        (subprocess/wait process)
        (cls to-codex)
        (cls from-codex)))
  nil)
```

Here's a quick example of how to use it... here we're going to start the server, make sure it boots up, exit it immediately saving its exit code, and then validate that the server global is cleared.

```rbel example=start-stop-server
(let server (codex-app-server/start)
  (let process (car server)
    (let status (subprocess/status process)
      (codex-app-server/stop)
      (list status (subprocess/status process) codex-app-server/server))))
=> (running 137 nil)
```

## Calling the app server

Codex's app server is an RPC style server that sends and receives JSONL by default. While we could use a streaming option for latency benefits, for now we're starting with JSONL send and receive so we can get things right, and leave streaming to a future opportunity.

```rbel code=codex-messages
(def codex-app-server/send (message)
  (rbel/write-text (json/encode message) (caddr codex-app-server/server))
  (rbel/write-text (list \lf) (caddr codex-app-server/server)))

(def codex-app-server/receive (deadline)
  (let line (subprocess/read-line (cadr codex-app-server/server) deadline)
    (if (id line 'timeout) (err 'codex-app-server-timed-out)
        (no line) (err 'codex-app-server-closed)
        (json/decode line))))

(def codex-app-server/initialize ()
  (codex-app-server/send
    '(object ("id" "initialize") ("method" "initialize")
      ("params" (object
        ("clientInfo" (object ("name" "rbel") ("version" "0.1.0")))))))
  (let response (codex-app-server/receive (rbel/deadline 30))
    (if (or (no (id (car response) 'object))
            (no (= (std/field (cdr response) "id") "initialize"))
            (no (std/field (cdr response) "result")))
        (err 'codex-initialization-failed))
    (codex-app-server/send '(object ("method" "initialized")))
    response))
```

Here we'll start the server, and run its initialize handshake.

```rbel example=initialize-server
(codex-app-server/start)
(let response (codex-app-server/initialize)
  (list (std/field (cdr response) "id")
        (car (std/field (cdr response) "result"))))
=> ("initialize" object)
```

## Starting threads

Codex mostly operates through conversation threads. These are typical LLM chats, but formatted especially for enhanced computer usage and information presentation. We use threads for a variety of purposes throughout CWR.

```rbel code=codex-threads
(def codex-app-server/thread-request (method params)
  (codex-app-server/send
    (list 'object (list "id" method) (list "method" method) (list "params" params)))
  (withs (deadline (rbel/deadline 30)
          response (codex-app-server/receive deadline))
    (while (and (std/field (cdr response) "method")
                (no (std/field (cdr response) "id")))
      (set response (codex-app-server/receive deadline)))
    (if (or (std/field (cdr response) "method")
            (no (= (std/field (cdr response) "id") method))
            (no (std/field (cdr response) "result")))
        (err 'codex-thread-request-failed))
    (std/field (cdr response) "result")))

(def codex-app-server/start-thread ()
  (codex-app-server/thread-request "thread/start" '(object)))
```

```rbel example=start-thread
(set example-thread (codex-app-server/start-thread))
(car (std/field (cdr example-thread) "thread"))
=> object
```

## Turn management

Once we have a thread, the next thing is to send a message to it. When we cede control of a turn to Codex, that's "starting a turn", which means Codex will run as long as it likes and then return control to us when its agents decide.

```rbel code=codex-start-turn
(def codex-app-server/start-turn (thread-id text)
  (codex-app-server/send
    (list 'object '("id" "turn/start") '("method" "turn/start")
      (list "params"
        (list 'object (list "threadId" thread-id)
          (list "input" (list 'array
            (list 'object '("type" "text") (list "text" text)
              '("text_elements" (array)))))))))
  "turn/start")
```

So this is us starting a turn with Codex.

```rbel example=start-turn
(let thread (std/field (cdr example-thread) "thread")
  (codex-app-server/start-turn (std/field (cdr thread) "id") "Hello Codex!"))
=> "turn/start"
```

## Handle events and server requests

## Resume a thread

```rbel code=codex-resume-thread
(def codex-app-server/resume-thread (thread-id)
  (codex-app-server/thread-request "thread/resume"
    (list 'object (list "threadId" thread-id))))
```
