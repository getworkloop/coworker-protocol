# Conversation discovery

An assistant can cite an earlier decision even when the question arrives
in a new conversation. CWR checks who can read the evidence before it
looks for a match. If anyone in the new conversation lacks access, CWR
leaves that evidence out, even if it answers the question.

Call `cwr/discover--conversations` to list conversations, search for a
phrase or read from a message. The [host](../../projects/teamworkloop/cwr.rbel.md)
supplies the session, the conversation where the question arrived, the
request message and a directory of conversation numbers, titles, parent IDs,
source message IDs and optional state. Readable conversations include
`state` when supplied. An archived conversation remains readable, but
coordination requires an open conversation.
The host translates each tool name to `'list`, `'search`, `'browse` or
`'navigate`. Requests, rows and cursors use symbol keys. An author is a
coworker reference. Titles, queries and excerpts remain text.

## Who can read the evidence?

CWR reads the conversation and each message at the same checkpoint.
The third field of a record lists its readers. The fourth holds its data.
A member who joined yesterday might see the conversation but lack access
to last week’s decision. Both records must include everyone in the audience.

```rbel code
(namespace cwr)
(define-function read--shared-record (graph actor audience ref checkpoint)
  (let row (safe (cwr/read--record graph actor ref checkpoint))
    (when (and row (all? audience (function (reader) (contains? (third row) reader))))
      (third (rest row)))))
```

## Read a conversation and its origin

Use a trusted directory row and the audience of the answer. The session
must be able to read each record too. A later invite can expose the current
purpose without exposing the message that started the branch.

```rbel code
(define-function read--conversation-metadata (session audience row)
  (with (access (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         actor (first access) graph (second access)
         checkpoint (first (cwr/get--graph-state graph))
         checked (cwr/check--discussion graph)
         (number title parent source . rest-row) row
         data (read--shared-record graph actor audience (cwr/create--ref graph 'conversation number) checkpoint))
    (when data
      (with (origin (when (and parent (> parent 0)) (cwr/create--ref graph 'conversation parent))
             visible (and origin (read--shared-record graph actor audience origin checkpoint))
             message (when (and visible source (> source 0))
                       (read--shared-record graph actor audience (cwr/create--ref graph 'message source) checkpoint)))
        (record/create 'conversation number 'title title
          'parent (if visible parent 0)
          'source (if (and message (= origin (record/get message 'conversation_ref))) source 0)
          'summary (record/get data 'summary "")
          'revision (record/get data 'summary_revision 0)
          'editor (record/get data 'summary_editor ""))))))
(export read--conversation-metadata)
```

## Find a phrase in a long message

`(find--phrase "the decision" "decision")` returns the text starting at
“decision”. RBel puts the function first and its arguments after it.
Search matches the exact spelling and case.

```rbel code
(define-function find--phrase (text query)
  (while (and text (not (starts-with? text query)))
    (set text (rest text)))
  text)
```

Browse reads 384 characters at a time. Search looks ahead by the length
of the query so it can find a phrase that starts at character 380 and
ends on the next page. The second result gives the next offset, or
`nil` when the caller can stop reading this message.

```rbel code
(define-function read--excerpt (body offset query)
  (when (and (> offset 0) (>= offset (length body))) (error 'unavailable))
  (with (text (drop body offset)
         window (take text (if query (+ 384 (length query)) 384))
         excerpt (if query (find--phrase window query) window))
    (list excerpt
          (when (and (not (and query excerpt)) (drop text 384)) (+ offset 384)))))
```

## Cite a message or continue reading

Conversation IDs survive title changes. A message adds its number,
author and excerpt so the assistant can cite the original post.

```rbel code
(define-function create--discovery-row (entry message data text)
  (append (record/create 'conversation_id (first entry) 'title (take (second entry) 160))
    (let state (first (drop entry 4))
      (when (contains? '("open" "archived") state) (record/create 'state state)))
    (when message
      (record/create 'message_id message
                     'author (record/get data 'author_ref)
                     'text (take text 384)))))
```

A page returns up to eight rows. CWR counts up to 32 shared conversations
and messages toward each page, so a search can return an empty page with
more to read. The `next` record points to the first unread conversation,
message or character. Both the directory and message readers pass on
the same page. A shared record costs one read even if it adds no row.

```rbel code
(define-function page-full? (page)
  (or (= (record/get page 'remaining) 0) (>= (length (record/get page 'rows)) 8)))

(define-function count--read (page)
  (record/with page 'remaining (- (record/get page 'remaining) 1)))

(define-function add--row (page row)
  (record/with page 'rows (prepend (record/get page 'rows) row)))
```

A position can name a conversation, a message within it or an offset
within that message. Each supplied position must be a positive integer.

```rbel code
(define-function create--position (conversation message offset)
  (append (record/create 'conversation_id conversation)
          (when message (list (list 'message_id message)))
          (when offset (list (list 'offset offset)))))

(define-function read--position (args field)
  (when (get field args)
    (let number (record/get args field)
      (unless (and (integer? number) (> number 0)) (error 'invalid-position))
      number)))
```

## Read one conversation

### Find the starting message

Browse includes the requested message. For example, starting at message
6 in a conversation with posts 5, 6 and 10 leaves 6 and 10 to check.

```rbel code
(define-function start--messages (messages anchor)
  (if anchor
      (or (bel/some (function (key) (= anchor (third key))) messages)
          (error 'unavailable))
      messages))
```

### Read a visible message

The post must belong to this conversation, precede the request and be
visible to everyone who can read the answer. Skip hidden posts during
a scan. When the caller asks for one explicitly, give the same error as
for a missing post.

```rbel code
(define-function read--visible-message (key ref source read-shared anchor)
  (let data (and (< (third key) (third source)) (read-shared key))
    (if (and data (= ref (record/get data 'conversation_ref))) data
        anchor (error 'unavailable))))
```

### Collect a page

Browse collects each visible excerpt. Search stops at the first match
and checks the title only after exhausting the posts. When a page fills,
the next visible post supplies the position for the following page.

```rbel code
(define-function collect--messages (messages ref entry read-message query position page)
  (with ((anchor offset) position
         unread (start--messages messages anchor)
         number (third ref) found nil)
    (while (and unread (not found) (not (record/get page 'next)))
      (with (key (first unread) id (third key) data (read-message key ref anchor))
        (when data
          (if (page-full? page)
              (set page (record/with page 'next (create--position number id nil)))
              (let (excerpt more) (read--excerpt (record/get data 'text) offset query)
                (set page (count--read page))
                (when excerpt
                  (set page (add--row page (create--discovery-row entry id data excerpt))
                       found query))
                (when more
                  (set page (record/with page 'next (create--position number id more)))))))
        (set unread (rest unread) anchor nil offset 0)))
    (if (and query (not found) (not (record/get page 'next)) (find--phrase (second entry) query))
        (add--row page (create--discovery-row entry nil nil nil))
        page)))
```

## Walk the directory

CWR visits conversations in directory order. It checks access before
counting a conversation or using its number in `next`. Once the page
fills, the first readable conversation marks where to resume.

```rbel code
(define-function collect--conversations (directory graph read-shared source browse query room position)
  (when room
    (set directory (or (bel/some (function (entry) (= room (first entry))) directory)
                       (error 'unavailable))))
  (with (page (record/create 'rows nil 'remaining 32 'next nil)
         read-message (function (key ref anchor)
                        (read--visible-message key ref source read-shared anchor)))
    (while (and directory (not (record/get page 'next)))
      (with (entry (first directory) number (first entry)
             ref (cwr/create--ref graph 'conversation number)
             thread (read-shared ref))
        (if (not thread) (when room (error 'unavailable))
            (page-full? page) (set page (record/with page 'next (create--position number nil nil)))
            (or query browse)
            (set page (collect--messages (record/get thread 'message_refs) ref entry
                                         read-message query position (count--read page)))
            (set page (add--row (count--read page) (create--discovery-row entry nil nil nil))))
        (set room nil position '(nil 0) directory (unless browse (rest directory)))))
    (record/create 'results (reverse (record/get page 'rows))
                   'next (record/get page 'next))))
```

## Navigate from a conversation

With no arguments, `'navigate` starts where the request
arrived. Supply `conversation_id` to inspect another readable conversation.
The `conversation` record survives an empty page. Its parent and source
are optional. A source must also be a browsable post in that parent.
Omission leaves the relationship unknown to this audience.

Filter by the stored parent before paging. Only readable direct children
appear in `results`. Pass all of `next` back to continue the same listing.

```rbel code
(define-function visible--origin (entry directory graph read-shared source)
  (with (parent (third entry) post (third (rest entry))
         row (and parent (> parent 0) (get parent directory))
         ref (and row (cwr/create--ref graph 'conversation parent))
         thread (and ref (read-shared ref)))
    (when thread
      (let key (and post (> post 0) (cwr/create--ref graph 'message post))
        (append (record/create 'parent_conversation_id parent 'parent_title (take (second row) 160))
          (when (and key (contains? (record/get thread 'message_refs) key)
                     (read--visible-message key ref source read-shared nil))
            (record/create 'source_message_id post)))))))

(define-function navigate--conversation (directory graph read-shared source number cursor)
  (with (entry (get number directory)
         thread (and entry (read-shared (cwr/create--ref graph 'conversation number)))
         summary (record/get thread 'summary ""))
    (unless thread
      (error 'unavailable))
    (with (children (filter directory (function (row) (= number (third row))))
           page (collect--conversations children graph read-shared source nil nil cursor '(nil 0))
           next (record/get page 'next))
      (record/create 'conversation
        (append (create--discovery-row entry nil nil nil)
                (unless (= summary "") (record/create 'summary summary))
                (visible--origin entry directory graph read-shared source))
        'results (record/get page 'results)
        'next (when next (record/create 'conversation_id number
                                         'branch_id (record/get next 'conversation_id)))))))
```

## Resolve one live target

The host checks the published graph before passing exactly one numeric ID.
Follow the message back to its conversation and check membership in both
directions. Reuse navigation’s origin checks without listing children.

```rbel code
; Wire IDs can arrive as unary Bel integers. Reparse their decimal form
; so ordering large IDs uses the compact integer comparison.
(define-function compact--position (id)
  (rbel/integer/from-text (rbel/integer/to-text id)))

(define-function resolve--target (directory graph read-shared source room anchor)
  (with (key (when anchor (cwr/create--ref graph 'message anchor))
         data (when (and key (< (compact--position anchor) (compact--position (third source))))
                (read-shared key))
         ref (if room (cwr/create--ref graph 'conversation room)
                 data (record/get data 'conversation_ref))
         entry (and ref (get (third ref) directory))
         thread (and entry (= ref (cwr/create--ref graph 'conversation (first entry)))
                     (read-shared ref)))
    (unless (and thread (or room (contains? (record/get thread 'message_refs) key)))
      (error 'unavailable))
    (record/create 'results
      (list (append (create--discovery-row entry anchor data (when data (record/get data 'text "")))
                    (visible--origin entry directory graph read-shared source)))
      'next nil)))
```

## Ask about an earlier decision

CWR checks the session’s `read-resource` grant and verifies that the
request belongs to the conversation whose readers will see the answer.
A search needs a phrase. Browse needs a conversation number. An offset
only makes sense within a specific message.

The TeamWorkloop host reserves Scheduler for delivery. It never receives
provider context. Exclude only that identity from the answer audience in
that host. Ordinary discovery still checks every reader. Tool arguments
cannot select the audience.

```rbel code
(define-function discover--for-readers (session origin source directory mode args delivery)
  (with (access (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         actor (first access) graph (second access)
         checkpoint (first (cwr/get--graph-state graph))
         checked (cwr/check--discussion graph)
         readers (third (cwr/read--record graph actor origin checkpoint))
         audience (if delivery (filter readers (function (reader) (not (identical? reader delivery))))
                      readers)
         request (third (rest (cwr/read--record graph actor source checkpoint)))
         read-shared (function (ref) (read--shared-record graph actor audience ref checkpoint))
         resolve (identical? mode 'resolve)
         navigate (identical? mode 'navigate)
         cursor (read--position args 'branch_id)
         search (identical? mode 'search)
         browse (identical? mode 'browse)
         query (record/get args 'query)
         room (read--position args 'conversation_id)
         anchor (read--position args 'message_id)
         offset (or (read--position args 'offset) 0))
    (unless (and (= origin (record/get request 'conversation_ref))
                 (or (and resolve (= 1 (length args)) (or room anchor))
                     navigate search browse (identical? mode 'list))
                 (or navigate (not cursor))
                 (or resolve (not anchor) search browse)
                 (or (= offset 0) anchor)
                 (or resolve room (not (or browse anchor)))
                 (if search (and query (string? query) (<= (length query) 128)) (not query)))
      (error 'invalid-discovery))
    (if resolve (resolve--target directory graph read-shared source room anchor)
        navigate (navigate--conversation directory graph read-shared source (or room (third origin)) cursor)
        (collect--conversations directory graph read-shared source browse query room (list anchor offset)))))

(define-function discover--conversations (session origin source directory mode args)
  (discover--for-readers session origin source directory mode args nil))

(define-function discover--teamworkloop-conversations (session origin source directory mode args)
  (discover--for-readers session origin source directory mode args 'scheduler))

(export discover--conversations)
(export discover--teamworkloop-conversations)
```

In the [runnable example](discovery-check.rbel.md), search for “decision”
and browse conversation 3 from message 6. Repeat the same operation with
the fields of `next`, keeping the query for a search, until `next` is `nil`. An empty `results` list alone does not end a search.
