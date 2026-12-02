# Stream primitives

The initial input and output are selected by passing nil to rdb or wrb. The public bindings rbel/stdin, rbel/stdout and rbel/stderr give explicit handles to the same ports and the separate diagnostic port. Standard handles restore into fresh per-evaluator ports. Live file streams cannot be exported in startup images.

The predefined chars table uses UTF-8, most significant bit first within each byte. It includes Latin-1 and every character in the bundled Bel guide. ops opens binary input or truncates an output file. cls rejects an incomplete output byte so closing cannot silently lose bits or append data. Reading an exhausted stream returns eof. The nonblocking `rdb` returns nil when a pipe has no available input.
`rdc` and `peek` wait for a character or EOF. Write an entire UTF-8
string and flush it with `(rbel/write-text text output)`, where `output`
is an open stream handle or nil for the initial output.

Run the captured CLI checks with a native build or with Wasmtime and a disposable preopened directory.

```sh
python3 projects/bel-source-completion/check-streams.py /tmp/rbel
python3 projects/bel-source-completion/check-streams.py --wasi wasmtime --dir=. /tmp/rbel.wasm
```

Check the Codex app-server transport with the native binary and a Codex CLI
on PATH. The smoke test sends an initialize request from Bel and reads the
server's response in Bel while both pipes are open.

```sh
python3 projects/bel-source-completion/check-codex-stdio.py /tmp/rbel
```

Use `(rbel/read-line input)` for a blocking UTF-8 line transport. Pass
`rbel/stdin` or omit the argument for standard input. The result includes
the terminating LF, including for an empty line. The stream retains bytes
after LF for the next call. A clean EOF returns `nil`. EOF after a partial
line and invalid UTF-8 in a complete line raise errors.

On each input handle, the first line read selects line mode. A successful
bit read or bit EOF selects bit mode. A mode mismatch raises an error before
consuming input. Use separate handles for line transport and the bit and
character readers. Line mode blocks the evaluator until a complete line,
EOF, or an I/O error. The caller owns the JSON protocol.

Run `check-codex-stdio.py --benchmark <rbel>` for the 64-, 256-, and
1,024-byte warm echoes. Run `check-codex-stdio.py <rbel>` for the live
initialize handshake, or add `--turn` to exercise streaming text and
completion with a fixed prompt. `--direct` connects the same driver
directly to the app-server as a control.

For live gameplay, the [Pocket Monsters REPL guide](../../areas/cwp/text-adventuring/play-pocket-monsters.rbel.md) uses a Rust adapter that owns the Codex connection across moves. The Python commands above exercise the RBel line transport.
