# Conversation observations

CWR prepares the current response invocation and a small selection of shared
messages for a model-backed coworker. The original messages stay in the graph
and can be read through the coworker's session. The model host decides how to
deliver the observation to its provider.

```rbel code=observation
(load "model-response.rbel.md")

(if (no (get 'cwr/observation-graphs globe id))
  (do (set cwr/observation-graphs nil)
      (set cwr/observation-graph-number 0)))

(def cwr/observation-graph-id (graph)
  (let known (find (fn (entry) (id (car entry) graph)) cwr/observation-graphs)
    (if known (cadr known)
        (do (set cwr/observation-graph-number (+ cwr/observation-graph-number 1))
            (set cwr/observation-graphs
              (cons (list graph cwr/observation-graph-number) cwr/observation-graphs))
            cwr/observation-graph-number))))

(def cwr/observation-take (n values)
  (if (or (no values) (<= n 0)) nil
      (cons (car values) (cwr/observation-take (- n 1) (cdr values)))))

(def cwr/observation-drop (n values)
  (if (or (no values) (<= n 0)) values
      (cwr/observation-drop (- n 1) (cdr values))))

(def cwr/browse-shared-messages (session conversation before grants)
  (withs (thread (std/field (cwr/read-resource session conversation 'latest grants) 'data)
          refs (std/field thread 'message_refs)
          end (or before (len refs)))
    (if (no (and (int end) (<= 0 end (len refs))))
        (err 'invalid-history-position))
    (let start (if (< end 4) 0 (- end 4))
      (list (list 'start start) (list 'end end)
        (list 'messages
          (map (fn (ref)
            (list (list 'message_ref ref)
                  (list 'message (std/field (cwr/read-resource session ref 'latest grants) 'data))))
            (cwr/observation-take (- end start) (cwr/observation-drop start refs))))))))

(def cwr/recent-message-refs (refs source count)
  (let matching (mem source (rev refs))
    (if (no matching) (err 'source-message-not-in-conversation))
    (rev (cwr/observation-take count matching))))

(def cwr/conversation-observation (session invocation source conversation grants)
  (withs (thread (std/field (cwr/read-resource session conversation 'latest grants) 'data)
          refs (std/field thread 'message_refs)
          selected (cwr/recent-message-refs refs source 4)
          messages (map (fn (ref)
            (list (list 'message_ref ref)
                  (list 'message (std/field (cwr/read-resource session ref 'latest grants) 'data))))
            selected)
          action (std/field (cwr/read-resource session invocation 'latest grants) 'data))
    (list (list 'invocation_ref invocation) (list 'action action)
          (list 'conversation_ref conversation) (list 'source_message_ref source)
          (list 'messages messages)
          (list 'earlier_messages_available
            (if (cwr/observation-drop 4 (mem source (rev refs))) t nil)))))

(def cwr/observed-model-respond (model-turn session-id session invocation source conversation instructions read-grants reply-grants)
  (withs ((actor graph) (cwr/demo-session session)
          observation (cwr/conversation-observation session invocation source conversation read-grants)
          integration (caddr (cwr/demo-session-binding session))
          key (list session-id (cwr/observation-graph-id graph) actor integration conversation)
          text (model-turn session invocation key observation instructions))
    (if (no (and text (string text))) (err 'missing-proposal-response))
    (cwr/request-invocation session conversation 'reply_to--message
      (list (list 'request_id (prs invocation))
            (list 'fulfills_invocation_ref invocation)
            (list 'reply (list (list 'text text))))
      reply-grants)))

(def cwr/observed-model-provider (model-turn session-id instructions read-grants reply-grants)
  (fn (session invocation action input contract)
    (if (id action 'respond_to--message)
        (cwr/observed-model-respond model-turn session-id session invocation
          (std/field input 'source_message_ref) (std/field input 'conversation_ref)
          instructions read-grants reply-grants)
        (err 'unsupported-observed-action))))
```
