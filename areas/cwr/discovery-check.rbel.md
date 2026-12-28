# Conversation discovery checks

An assistant answers a question in conversation 1 with a decision from
conversation 3. Everyone who will see the answer must be able to read
the original post. Run this example from the repository root with
`projects/rbel-log/target/debug/rbel-log :memory: areas/cwr/discovery-check.rbel.md`.

## Find the decision

B joined after message 5. Both A and B can read the decision in message
6. Message 9 asks the question, so message 10 comes too late to use.

```rbel code
(namespace nil)
(require "~cwr")
(set graph (cwr/initialize--graph
  '((ref demo) (runtime_ref local) (bindings ((assistant worker) (b guest)))
    (grants ((g assistant (read-resource))))
    (resources
      (((demo conversation 1) ((message_refs ((demo message 9)))) (a b assistant))
       ((demo conversation 2) ((summary "private") (message_refs ((demo message 4)))) (a assistant))
       ((demo conversation 3)
        ((message_refs ((demo message 5) (demo message 6) (demo message 10)))) (a b assistant))
       ((demo message 4) ((conversation_ref (demo conversation 2)) (text "secret")) (a assistant))
       ((demo message 5) ((conversation_ref (demo conversation 3)) (text "secret")) (a assistant))
       ((demo message 6)
        ((conversation_ref (demo conversation 3)) (author_ref a) (text "the decision")) (a b assistant))
       ((demo message 9) ((conversation_ref (demo conversation 1)) (text "request")) (a b assistant))
       ((demo message 10) ((conversation_ref (demo conversation 3)) (text "secret")) (a b assistant)))))))
(set reader (cwr/open--session graph 'assistant))
(define-function discover (session name args)
  (cwr/discover--conversations session '(demo conversation 1) '(demo message 9)
    '((1 "group") (2 "secret" 0 0 "archived") (3 "project")) name args))
(define-function check (value) (unless value (error 'discovery-check-failed)))
```

The search returns a matching excerpt. Pass the two IDs from that result
to browse and check the author’s full wording.

```rbel code
(set result (discover reader 'search '((query "decision"))))
(check (= result
          '((results (((conversation_id 3) (title "project")
                         (message_id 6) (author a) (text "decision"))))
            (next nil))))
(define-function first-result (page)
  (first (record/get page 'results)))
(set hit (first-result result))
(set discussion (discover reader 'browse
  (list (list 'conversation_id (record/get hit 'conversation_id))
        (list 'message_id (record/get hit 'message_id)))))
(check (= (record/get (first-result discussion) 'text) "the decision"))
```

A search for “project” matches only the title. The result names the
conversation without attributing the match to a post.

```rbel code
(check (= (discover reader 'search '((query "project")))
          '((results (((conversation_id 3) (title "project"))))
            (next nil))))
```

## Check origins before showing Summary

```rbel code
(define-function metadata (parent source)
  (cwr/read--conversation-metadata reader '(a b) (list 1 "branch" parent source)))
(check (not (cwr/read--conversation-metadata reader '(a b) '(2 "private" 0 0))))
(check (= "private" (record/get (cwr/read--conversation-metadata reader '(a) '(2 "private" 0 0)) 'summary)))
(check (= 0 (record/get (metadata 2 4) 'parent)))
(check (= 0 (record/get (metadata 2 4) 'source)))
(check (= 3 (record/get (metadata 3 5) 'parent)))
(check (= 0 (record/get (metadata 3 5) 'source)))
(check (= 0 (record/get (metadata 3 9) 'source)))
(check (= 6 (record/get (metadata 3 6) 'source)))
```

## Protect earlier and private messages

“secret” appears in the private conversation, before B joined and after
the request. None of those matches qualifies. A direct request for a
hidden ID fails just like a request for an unknown ID such as 99.

```rbel code
(check (= (cwr/discover--conversations reader '(demo conversation 1) '(demo message 9)
            '((1 "group" 0 0 "open") (2 "secret" 0 0 "archived") (3 "project" 0 0 "archived"))
            'list nil)
          '((results (((conversation_id 1) (title "group") (state "open"))
                      ((conversation_id 3) (title "project") (state "archived"))))
            (next nil))))
(check (= (discover reader 'search '((query "secret")))
          '((results nil) (next nil))))
(check (not (safe (discover (cwr/open--session graph 'b) 'list nil))))
(each id '(2 99)
  (check (not (safe (discover reader 'browse (list (list 'conversation_id id)))))))
(each id '(5 10 99)
  (check (not (safe (discover reader 'browse
                     (list (list 'conversation_id 3) (list 'message_id id)))))))
(check (not (safe (discover reader 'search nil))))
; The host matches a pending job by its printed reference.
(check (= (to-text '(launch response 6)) "(launch response 6)"))
```

## Resolve a single target

```rbel code
(check (= (discover reader 'resolve '((message_id 6)))
          '((results (((conversation_id 3) (title "project")
                       (message_id 6) (author a) (text "the decision"))))
            (next nil))))
(define-function resolve-branch (parent post)
  (first-result (cwr/discover--teamworkloop-conversations reader '(demo conversation 1) '(demo message 9)
    (list (list 1 "branch" parent post) '(2 "secret") '(3 "project"))
    'resolve '((conversation_id 1)))))
(check (= (resolve-branch 3 6)
          '((conversation_id 1) (title "branch") (parent_conversation_id 3)
            (parent_title "project") (source_message_id 6))))
(check (= (resolve-branch 2 4) '((conversation_id 1) (title "branch"))))
(check (not (get 'source_message_id (resolve-branch 3 5))))
(each args '(nil ((message_id 6) (conversation_id 3)) ((message_id 4)) ((message_id 5))
             ((message_id 9)) ((message_id 10)) ((message_id 99)) ((message_id 9000))
             ((conversation_id 2)) ((conversation_id 99)))
  (check (not (safe (discover reader 'resolve args)))))
(check (not (safe (discover (cwr/open--session graph 'b) 'resolve '((message_id 6))))))
```

## Navigate without revealing a restricted origin

Use the same reader and audience as the decision example. A visible
branch can have a private parent, an older source, no source, or a
source that belongs elsewhere. Only the shared decision yields a post ID.

```rbel code
(define-function origin-for (parent post)
  (record/get (cwr/discover--conversations reader '(demo conversation 1) '(demo message 9)
    (list (list 1 "branch" parent post) '(2 "secret" 0 0) '(3 "project" 0 0))
    'navigate nil) 'conversation))
(set branch-info '((conversation_id 1) (title "branch")))
(set with-parent (append branch-info '((parent_conversation_id 3) (parent_title "project"))))
(check (= (origin-for 2 4) branch-info))
(each post '(0 4 5 9 10 99)
  (check (= (origin-for 3 post) with-parent)))
(check (= (origin-for 3 6) (append with-parent '((source_message_id 6)))))
(each id '(2 99)
  (check (not (safe (discover reader 'navigate
                       (list (list 'conversation_id id)))))))
```

## Skip a private conversation between pages

The first eight titles fill the page. Conversation 2 comes next in the
directory, but B cannot read it. The next page must start at 3. If 2 is
the last entry, the first page already contains every visible title.

```rbel code
(set titles '((1 "group") (4 "four") (5 "five") (6 "six") (7 "seven")
              (8 "eight") (9 "nine") (10 "ten") (2 "private") (3 "project")))
(set directory-graph (cwr/initialize--graph
  (record/create 'ref 'demo 'runtime_ref 'local 'bindings '((assistant worker))
    'grants '((g assistant (read-resource)))
    'resources (prepend
      (map (prepend titles '(12 "twelve")) (function ((id title))
        (list (list 'demo 'conversation id) '((message_refs nil))
              (if (= id 2) '(a assistant) '(a b assistant)))))
      '((demo message 11) ((conversation_ref (demo conversation 1))) (a b assistant))))))
(set directory-reader (cwr/open--session directory-graph 'assistant))
(define-function list-titles (directory position)
  (cwr/discover--conversations directory-reader '(demo conversation 1) '(demo message 11)
    directory 'list position))
(set first-titles (list-titles titles nil))
(check (= (length (record/get first-titles 'results)) 8))
(set resume (record/get first-titles 'next))
(check (= resume '((conversation_id 3))))
(check (= (list-titles titles resume)
          '((results (((conversation_id 3) (title "project")))) (next nil))))
(check (identical? (record/get (list-titles (take titles 9) nil) 'next) nil))
```

## Continue through direct branches only

Conversation 2 is private and sits just beyond the first page. Never
issue its ID as a cursor or accept it as a starting point.

```rbel code
(define-function navigate (args)
  (cwr/discover--conversations directory-reader '(demo conversation 1) '(demo message 11)
    (prepend (map titles (function ((id title)) (list id title (if (= id 1) 0 1) 0)))
             '(12 "twelve" 1 0))
    'navigate args))
(set branches (navigate nil))
(check (= (length (record/get branches 'results)) 8))
(set continuation (record/get branches 'next))
(check (= continuation '((conversation_id 1) (branch_id 3))))
(check (= (navigate continuation)
          '((conversation ((conversation_id 1) (title "group")))
            (results (((conversation_id 3) (title "project")))) (next nil))))
(each id '(1 2 99)
  (check (not (safe (navigate (list (list 'branch_id id)))))))
```

## Resume at the next visible message

Eight posts fill the first page. B cannot see post 9, so the next page
starts at 10. Browsing from that position returns post 10 exactly once.

```rbel code
(set posts (map '(1 2 3 4 5 6 7 8 9 10) (function (id) (list 'demo 'message id))))
(set post-graph (cwr/initialize--graph
  (record/create 'ref 'demo 'runtime_ref 'local 'bindings '((assistant worker))
    'grants '((g assistant (read-resource)))
    'resources (append
      (list (list '(demo conversation 1) (record/create 'message_refs posts) '(a b assistant))
            '((demo message 11) ((conversation_ref (demo conversation 1))) (a b assistant)))
      (map posts (function (ref)
        (list ref '((conversation_ref (demo conversation 1)) (author_ref a) (text "post"))
              (if (= (third ref) 9) '(a assistant) '(a b assistant)))))))))
(set post-reader (cwr/open--session post-graph 'assistant))
(define-function browse-posts (position)
  (cwr/discover--conversations post-reader '(demo conversation 1) '(demo message 11)
    '((1 "group")) 'browse position))
(set first-posts (browse-posts '((conversation_id 1))))
(check (= (length (record/get first-posts 'results)) 8))
(set next-post (record/get first-posts 'next))
(check (= next-post '((conversation_id 1) (message_id 10))))
(check (= (browse-posts next-post)
          '((results (((conversation_id 1) (title "group")
                         (message_id 10) (author a) (text "post"))))
            (next nil))))
```

## Continue inside a long message

Put “decision” across the 384-character boundary. Browse returns the
second half of the word on the next page. Search finds the whole word
on the first page, but needs another page to reach “boundary”.

```rbel code
(set padding "0123456789abcdef")
(each n '(1 2 3 4 5) (set padding (append padding padding)))
(set long-graph (cwr/initialize--graph
  (record/create 'ref 'demo 'runtime_ref 'local 'bindings '((assistant worker))
    'grants '((g assistant (read-resource)))
    'resources (list
      '((demo conversation 1) ((message_refs ((demo message 9)))) (a assistant))
      '((demo conversation 3) ((message_refs ((demo message 6)))) (a assistant))
      (list '(demo message 6)
        (record/create 'conversation_ref '(demo conversation 3) 'author_ref 'a
                       'text (append (take padding 380) "decision after boundary")) '(a assistant))
      '((demo message 9) ((conversation_ref (demo conversation 1)) (text "request")) (a assistant))))))
(set long-reader (cwr/open--session long-graph 'assistant))
(define-function browse (args)
  (cwr/discover--conversations long-reader '(demo conversation 1) '(demo message 9)
    '((3 "report")) 'browse args))
(set first-page (browse '((conversation_id 3))))
(set cursor (record/get first-page 'next))
(check (= (record/get cursor 'offset) 384))
(check (= (record/get (first-result (browse cursor)) 'text) "sion after boundary"))
```

The first search page for “boundary” has no results. Its position tells
the caller to repeat the same query farther into the message.

```rbel code
(define-function search (query position)
  (cwr/discover--conversations long-reader '(demo conversation 1) '(demo message 9)
    '((3 "report")) 'search (prepend position (list 'query query))))
(check (first-result (search "decision" nil)))
(set empty-page (search "boundary" nil))
(check (not (record/get empty-page 'results)))
(check (= cursor (record/get empty-page 'next)))
(check (= (record/get (first-result (search "boundary" cursor)) 'text) "boundary"))
(rbel/write-text "discovery checks passed" rbel/stdout)
```
