# Conversation discovery

An assistant can cite an earlier decision even when the question arrives
in a new conversation. CWR checks who can read the evidence before it
looks for a match. If anyone in the new conversation lacks access, CWR
leaves that evidence out, even if it answers the question.

Call `cwr/discover--conversations` to list conversations, search for a
phrase or read from a message. The [host](../../projects/teamworkloop/cwr.rbel.md)
supplies the session, the conversation where the question arrived, the
request message and a directory of conversation numbers and public titles.
The assistant chooses the operation, search phrase and starting position.

## Who can read the evidence?

CWR reads the conversation and each message at the same checkpoint.
The third field of a record lists its readers. The fourth holds its data.
A member who joined yesterday might see the conversation but lack access
to last week’s decision. Both records must include everyone in the audience.

```rbel code
(namespace cwr)
(def read--shared-record (graph actor audience ref checkpoint)
  (let row (safe (cwr/read--record graph actor ref checkpoint))
    (when (and row (all? audience (function (reader) (contains? (third row) reader))))
      (third (rest row)))))
```

## Find a phrase in a long message

`(find--phrase "the decision" "decision")` returns the text starting at
“decision”. RBel puts the function first and its arguments after it.
Search matches the exact spelling and case.

```rbel code
(def find--phrase (text query)
  (while (and text (not (starts-with? text query)))
    (set text (rest text)))
  text)
```

Browse reads 384 characters at a time. Search looks ahead by the length
of the query so it can find a phrase that starts at character 380 and
ends on the next page. The second result gives the next offset, or
`nil` when the caller can stop reading this message.

```rbel code
(def read--excerpt (body offset query)
  (when (and (> offset 0) (>= offset (length body))) (error 'unavailable))
  (with (text (drop body offset)
         window (take text (if query (+ 384 (length query)) 384))
         excerpt (if query (find--phrase window query) window))
    (list excerpt
          (when (and (not (and query excerpt)) (drop text 384)) (+ offset 384)))))
```

## Cite a message or continue reading

A title alone identifies a conversation. A message adds its number,
author and excerpt so the assistant can cite the original post.

```rbel code
(def create--discovery-row (number title message data text)
  (append (list 'object (list "conversation_id" number) (list "title" (take title 160)))
    (when message
      (list (list "message_id" message)
            (list "author" (symbol-to-text (record/get data 'author_ref)))
            (list "text" (take text 384))))))
```

A page returns up to eight rows. CWR counts up to 32 shared conversations
and messages toward each page, so a search can return an empty page with
more to read. The `next` object points to the first unread conversation,
message or character. The JSON decoder tags large
numbers, so CWR reads both forms.

```rbel code
(def page-full? (rows remaining)
  (or (= remaining 0) (>= (length rows) 8)))

(def create--position (conversation message offset)
  (append (list 'object (list "conversation_id" conversation))
          (when message (list (list "message_id" message)))
          (when offset (list (list "offset" offset)))))

(def read--position (args field)
  (when (get field args)
    (with (value (record/get args field)
           number (if (and (pair? value) (identical? (first value) 'number))
                      (rbel/integer/from-text (second value)) value))
      (unless (and (integer? number) (> number 0)) (error 'invalid-position))
      number)))
```

## Read one conversation

Browse starts at the requested message and includes it. Search stops
after the first matching post and falls back to the title if no post
matches. Both skip posts at or after the request. If the caller asks
for a specific post,
a hidden post and a missing one give the same error.

```rbel code
(def collect--messages
    (messages ref title read-shared source query anchor offset rows remaining)
  (when anchor
    (set messages (or (bel/some (function (key) (= anchor (third key))) messages)
                      (error 'unavailable))))
  (with (number (third ref) next 'null found nil)
    (while (and messages (not found) (identical? next 'null))
      (with (key (first messages) id (third key)
             data (and (< id (third source)) (read-shared key))
             visible (and data (= ref (record/get data 'conversation_ref))))
        (when (and anchor (not visible)) (error 'unavailable))
        (set anchor nil)
        (when visible
          (if (page-full? rows remaining)
              (set next (create--position number id nil))
              (let (excerpt more) (read--excerpt (record/get data 'text) offset query)
                (set remaining (- remaining 1) offset 0)
                (when excerpt
                  (set rows (prepend rows (create--discovery-row number title id data excerpt))
                       found query))
                (when more (set next (create--position number id more))))))
        (set messages (rest messages))))
    (when (and query (not found) (identical? next 'null) (find--phrase title query))
      (set rows (prepend rows (create--discovery-row number title nil nil nil))))
    (list rows remaining next)))
```

## Walk the directory

CWR visits conversations in directory order. It checks access before
counting a conversation or using its number in `next`. Once the page
fills, the first readable conversation marks where to resume.

```rbel code
(def collect--conversations
    (directory graph read-shared source browse query room anchor offset)
  (when room
    (set directory (or (bel/some (function (entry) (= room (first entry))) directory)
                       (error 'unavailable))))
  (with (rows nil next 'null remaining 32)
    (while (and directory (identical? next 'null))
      (with ((number title) (first directory)
             ref (cwr/create--ref graph 'conversation number)
             thread (read-shared ref))
        (if (not thread) (when room (error 'unavailable))
            (page-full? rows remaining) (set next (create--position number nil nil))
            (or query browse)
            (let (results left position)
                (collect--messages (record/get thread 'message_refs) ref title
                                   read-shared source query anchor offset rows (- remaining 1))
              (set rows results remaining left next position))
            (set rows (prepend rows (create--discovery-row number title nil nil nil))
                 remaining (- remaining 1)))
        (set room nil anchor nil offset 0 directory (unless browse (rest directory)))))
    (list 'object (list "results" (prepend (reverse rows) 'array)) (list "next" next))))
```

## Ask about an earlier decision

CWR checks the session’s `read-resource` grant and verifies that the
request belongs to the conversation whose readers will see the answer.
A search needs a phrase. Browse needs a conversation number. An offset
only makes sense within a specific message.

```rbel code
(define-function discover--conversations (session origin source directory mode args)
  (with (access (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         actor (first access) graph (second access)
         checkpoint (first (cwr/get--graph-state graph))
         audience (third (cwr/read--record graph actor origin checkpoint))
         request (third (rest (cwr/read--record graph actor source checkpoint)))
         read-shared (function (ref) (read--shared-record graph actor audience ref checkpoint))
         search (= mode "cwr_search_conversations")
         browse (= mode "cwr_browse_conversation")
         query (record/get args "query")
         room (read--position args "conversation_id")
         anchor (read--position args "message_id")
         offset (or (read--position args "offset") 0))
    (unless (and (= origin (record/get request 'conversation_ref))
                 (or search browse (= mode "cwr_list_conversations"))
                 (or (not anchor) search browse)
                 (or (= offset 0) anchor)
                 (or room (not (or browse anchor)))
                 (if search (and query (string? query) (<= (length query) 128)) (not query)))
      (error 'invalid-discovery))
    (collect--conversations directory graph read-shared source browse query room anchor offset)))
(export discover--conversations)
```

In the [runnable example](discovery-check.rbel.md), search for “decision”
and browse conversation 3 from message 6. Repeat the same operation with
the fields of `next`, keeping the query for a search, until `next` is null.
