# Codex initialization JSON decoding

This warm case decodes a synthetic initialization response with the same
fields and string lengths as a 191-byte live response. All values are
fictional. Input preparation and library loading are outside the timer; the
benchmark checks the complete decoded value. The target is 1 ms.

```rbel code
(load "stdlib/json/json.rbel.md")
```

```rbel id=codex-initialize-decode example
(std/json/decode "{\"id\":\"initialize\",\"result\":{\"userAgent\":\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\",\"codexHome\":\"xxxxxxxxxxxxxxxxxxxxxx\",\"platformFamily\":\"xxxx\",\"platformOs\":\"xxxxx\"}}")
=> (("id" "initialize") ("result" (("userAgent" "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx") ("codexHome" "xxxxxxxxxxxxxxxxxxxxxx") ("platformFamily" "xxxx") ("platformOs" "xxxxx"))))
```
