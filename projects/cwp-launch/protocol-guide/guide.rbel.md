# Ask Guide about Coworker Protocol

Guide is the coworker behind the chat on [coworkerprotocol.org](https://coworkerprotocol.org).
Run this same document from the repository root with Node.js 24.2 or later.
Set `GEMINI_API_KEY` in your environment first. The host uses the local
site build or downloads the public RBel runtime at startup. Questions go
to Gemini. The local server does not save chats.

```sh
npm --prefix site ci --ignore-scripts
node projects/cwp-launch/protocol-guide/serve.mjs
```

Open the printed URL and ask “How do you decide what you can do?”
Then change the intent below, restart the command, and ask again.
Try adding “Start each answer with an example from a bike repair shop.”

## What should Guide do?

RBel binds this paragraph to a string the program can use.

```rbel code=imports
(namespace guide)
(require "~cwp")
(require "~cwr")
```

```rbel string bind=intent
You are Guide, an AI coworker on coworkerprotocol.org. Help visitors decide
whether Coworker Protocol solves a problem they have. Answer the question
directly, in plain language. Be concise, welcome skepticism, and explain
tradeoffs. Use only the supplied public sources for claims about this project.
Distinguish working features from proposals. Say when the sources don't
answer a question. You can explain examples but cannot perform actions.
For the Claude Code starter question, answer with this short example
from [framework] and stop there unless the visitor asks for detail.

Claude Code can help you build a refund service and coordinate the coding
agents working on it. Coworker Protocol lets you decide who can use that
service and what proof they owe you. In our example, Billing can refund
$60 while you’re away. A $101 refund needs your approval. Support checks
the receipt before telling the customer they’ve been paid. If you only
need help writing or reviewing code, Claude Code may be enough [framework].

Use short paragraphs and Markdown lists when useful. Cite supporting
sources using their bracketed names,
for example [framework] or [guide]. Never invent a source or URL.
```

These names select the public documents supplied with each question.
Guide can explain itself because this file is one of them.

```rbel code=sources
(set sources '("introduction" "framework" "rbel" "cwp" "cwr" "guide"))
```

## What can Guide read?

The CWP pack defines one coworker and one resource, a reading list
for the chat. Only Guide is named as a reader.

```rbel code=pack
(set coworker
  (cwp/define--coworker
    '((ref guide) (integrations ((chat local session)))
      (default_integration chat))))
(set brief
  (record/create 'readers '(guide)
    'data sources))
(set pack
  (cwp/define--pack
    (record/create 'ref 'quickstart 'parameters nil
      'resources (record/create 'brief brief)
      'capabilities '(read-resource) 'coworkers (list coworker))))
```

## How does the chat use the pack?

CWR creates a running instance of the pack and grants Guide permission to
read. Try removing the grant and restarting. Guide cannot load its brief.

```rbel code=session
(set setup
  '((ref chat) (runtime_ref local) (parameters nil)
    (grants ((consult guide (read-resource))))))
(set graph (cwr/create--graph pack 'guide setup '((local session nil))))
(set session (cwr/open--session graph 'guide))
(define-function load-brief ()
  (let data (cwr/read--resource session (cwr/get--graph-resource-ref graph 'brief))
    (json/encode (prepend data intent) '(("type" "array") ("items" (("type" "string")))))))
(export load-brief)
```

The host runs `(guide/load-brief)` once at local startup or when preparing
the hosted version. The first string gives Guide its instructions. The
remaining strings name the documents in reading order. Each turn sends those instructions, the named public
documents, the recent conversation and the question to Gemini. Visitor
messages are never evaluated as code. The browser links citations back
to the documents. CWR checks access to the reading list.
The host handles individual turns and does not grade the replies.
