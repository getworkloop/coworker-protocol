# Stream primitives

The initial input and output are selected by passing nil to rdb or wrb. The public bindings rbel/stdin, rbel/stdout and rbel/stderr give explicit handles to the same ports and the separate diagnostic port. Standard handles restore into fresh per-evaluator ports. Live file streams cannot be exported in startup images.

The predefined chars table uses UTF-8, most significant bit first within each byte. It includes Latin-1 and every character in the bundled Bel guide. ops opens binary input or truncates an output file. cls rejects an incomplete output byte so closing cannot silently lose bits or append data. Reading an exhausted stream returns eof. A pipe with no available input can return nil.

Run the captured CLI checks with a native build or with Wasmtime and a disposable preopened directory.

```sh
python3 projects/bel-source-completion/check-streams.py /tmp/rbel
python3 projects/bel-source-completion/check-streams.py --wasi wasmtime --dir=. /tmp/rbel.wasm
```
