# Resolve a conversational request

The host holds the sponsor ledger lock while we check the grant and
usage snapshot. Only the explicit command grammar may establish an open
intent. The model never supplies authority, graph identifiers or writes.

```rbel code
(require "~@/projects/inference/policy.rbel.md")
(set wire (list (json/schema/types/array) (json/schema/items (json/schema/types/string))))
(set instructions "You are a personal Workloop coworker. Talk naturally to the person and respond to their latest message in light of this conversation. Be concise and specific, usually under 100 words. Ask a short question if you need context. Do not invent facts. Never claim to have saved, scheduled or performed work. No tools.")
(bel/whilet line (rbel/read-line rbel/stdin)
  (with ((fund share size visitor limit total recent global active own verb title due) (json/decode line)
         route (inference/resolve (= fund 1) (= share 1) (and (> size 0) (<= size 2048))
                  visitor limit total recent global active own)
         establish (and (= route 'vertex-gemini)
                        (contains? '("remember" "record" "save" "create") verb)
                        (> (length title) 0) (<= (length title) 240)))
    (rbel/write-text
      (append (json/encode
        (list (to-text route) instructions (if establish title "") (if establish due "")
              (if establish (append "Verify the outcome: " title) "")) wire) (list \lf))
      rbel/stdout)))
```
