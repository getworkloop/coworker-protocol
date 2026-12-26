import { strict as assert } from "node:assert";
import { coordinationPage } from "./worker_transport.ts";
import {
  printData,
  printValue,
  readCall,
  readData,
  readValue,
  storeCommand,
} from "./wire.ts";
import {
  printEvent,
  readEvent,
  readRequest,
  request,
} from "./graph_protocol.ts";

Deno.test("Private pipes carry operations and plain lists", () => {
  assert.deepEqual(readCall("(ready)"), ["ready"]);
  assert.deepEqual(readCall("(messages)"), ["messages"]);
  assert.equal(storeCommand(["catalog-read"]), "(catalog-read)");
  assert.equal(
    storeCommand(["history", { member: "dan", conversation: 2 }]),
    '(history (member "dan") (conversation 2))',
  );
  assert.equal(
    storeCommand(["read-through", {
      member: "dan",
      conversation: 2,
      message: 9,
    }]),
    '(read-through (member "dan") (conversation 2) (message 9))',
  );
  assert.throws(() => storeCommand(["read-through", "dan", 9, "", 2]));
  const row = ["", [], null, false, 1797552000123, "one\r\ntwo", {
    files: [[]],
  }];
  const line = `(messages ${printValue(row)})`;
  assert(!line.includes("(array"));
  assert(!line.includes("(object"));
  const fields = [["files", [[]]]];
  assert.deepEqual(readCall(line), ["messages", [...row.slice(0, -1), fields]]);
  assert.equal(printValue({}), "()");
  assert.equal(printData({}), "(object)");
  for (
    const invalid of [
      '(array "ready")',
      '("ready")',
      "(messages (array))",
      '(messages (object ("key" "value")))',
      "(ready) (jobs)",
    ]
  ) {
    assert.throws(() => readCall(invalid));
  }
});

Deno.test("Private decimals use ordinary RBel numbers", () => {
  const nested = [[0.125, -1e-7], [1.25]];
  assert.deepEqual(readValue(printValue(nested)), nested);
  assert.deepEqual(readCall("(reply (0.125 1))"), ["reply", [0.125, 1]]);
  assert.throws(() => readValue("01"));
  assert.equal(printValue([0.125, -1e-7]), "(0.125 -1e-7)");
  assert.deepEqual(readCall("(reply 0.125 -1e-7 1e3)"), [
    "reply",
    0.125,
    -1e-7,
    1000,
  ]);
  assert.throws(() => printValue(2 ** 53));
  for (
    const token of ['(number "0.5")', "1e999", "9007199254740993", "1.", "01.5"]
  ) {
    assert.throws(() => readCall(`(reply ${token})`));
  }
  assert.equal(readData('(number "0.5")'), 0.5);
});

Deno.test("Private decimal values must survive a Deno round trip", () => {
  assert.deepEqual(readValue("(0.10 -1250E-4 1.00e+3 0e-400 5e-324)"), [
    0.1,
    -0.125,
    1000,
    0,
    Number.MIN_VALUE,
  ]);
  for (
    const token of [
      "1e-400",
      "-1e-400",
      "1.00000000000000001",
      "1.2e-323",
      "0.10000000000000001",
    ]
  ) {
    assert.throws(
      () => readCall(`(reply (${token}))`),
      /loses decimal precision/,
    );
  }
  assert.equal(readData('(number "1.00000000000000001")'), 1);
});

Deno.test("RBel data survives a line transport", () => {
  const value = [
    null,
    false,
    true,
    "",
    "𝄞 🌏\r\n\t\n",
    "\\n",
    'a"b',
    -1,
    65536,
    1797552000123,
    { "nested": [{}, [], { "line\nbreak": "" }] },
  ];
  const line = printData(value);
  assert(!/[\r\n]/.test(line));
  assert.deepEqual(readData(line), value);
  assert.deepEqual(
    readEvent(
      printEvent([
        "message",
        ["launch", "message", 65537],
        "dan",
        "one\ntwo",
        null,
        "r",
        1,
        1797552000123,
        [],
      ]),
    ),
    [
      "message",
      ["launch", "message", 65537],
      "dan",
      "one\ntwo",
      null,
      "r",
      1,
      1797552000123,
      [],
    ],
  );
});

Deno.test("Named requests carry one operation and preserve IDs", () => {
  for (const operation of ["read-through", "stop"]) {
    assert.deepEqual(
      readRequest(`(request "r" (${operation} (message 9) (conversation 2)))`),
      { operation, receipt: "r", conversation: 2, message: 9 },
    );
  }
  assert.deepEqual(
    readRequest('(request "c" (create-channel (name "#design")))'),
    ["c", "#design", 1, "create-channel", 0],
  );
  assert.deepEqual(
    readRequest(
      '(request "d" (duplicate-coworker (name builder) (from assistant)))',
    ),
    ["d", "duplicate-coworker", "builder", "assistant"],
  );
  assert.deepEqual(
    readRequest(
      '(request "join" (invite-coworker (name builder) (conversation 1)))',
    ),
    ["join", "invite-coworker", "builder", 1],
  );
  const text = 'quotes "🌏"\r\nkeep \\n';
  assert.deepEqual(
    readRequest(
      request("e", "edit-coworker", { instructions: text, name: "builder" }),
    ),
    ["e", "edit-coworker", "builder", { instructions: text }],
  );
  assert.deepEqual(
    readRequest(
      request("o", "observe", {
        message: 65537,
        conversation: 1,
        score: 0,
        version: 65538,
      }),
    ),
    ["o", "observations", [1, 65537, 65538, 0, null]],
  );
  for (
    const line of [
      "(list-coworkers) (list-coworkers)",
      '(request "r" (create-channel (name "#a") (name "#b")))',
      '(request "r" (send-message (conversation "builder") (text "duplicate-coworker") (files "assistant")))',
      '(request "r" (edit-coworker (name assistant) (instructions (run))))',
      '(request "r" (observe (score 1)))',
      "(unknown)",
    ]
  ) {
    assert.throws(() => readRequest(line));
  }
});

Deno.test("Coordination preserves the Codex page fields and empty grants", () => {
  assert.equal(
    printValue(coordinationPage(["permissions", []])),
    '(("results" ()) ("next" null))',
  );
  assert.equal(
    printValue(coordinationPage(["permissions", ["send", "branch"]])),
    '(("results" ((("operation" "send")) (("operation" "branch")))) ("next" null))',
  );
  assert.equal(
    printValue(coordinationPage(["branch", 8])),
    '(("results" ((("conversation_id" 8)))) ("next" null))',
  );
  assert.equal(
    printValue(coordinationPage(["sent", 8, 10])),
    '(("results" ((("conversation_id" 8) ("message_id" 10) ("status" "Posted without requesting work. Only a leading @coworker followed by a space starts work.")))) ("next" null))',
  );
  for (const status of ["pending", "stopped"] as const) {
    assert.equal(
      printValue(coordinationPage([status, 8, 10])),
      `(("results" ((("conversation_id" 8) ("message_id" 10) ("status" "${status}")))) ("next" null))`,
    );
  }
  assert.equal(
    printValue(coordinationPage(["answered", 8, 10, 14, "reviewer", "Done"])),
    '(("results" ((("conversation_id" 8) ("message_id" 10) ("reply_message_id" 14) ("author" "reviewer") ("text" "Done")))) ("next" null))',
  );
});

Deno.test("Both connections read the same roster", () => {
  assert.equal(readRequest("(list-coworkers)"), "(list-coworkers)");
  assert.deepEqual(
    readEvent(
      '(coworkers ((ref "builder") (actions ("reply"))) ((ref "dan") (actions nil)))',
    ),
    ["coworkers", [{ ref: "builder", actions: ["reply"] }, {
      ref: "dan",
      actions: [],
    }]],
  );
});

Deno.test("The log host and the RBel reader agree with the client", async () => {
  const folder = await Deno.makeTempDir();
  try {
    const document = folder + "/wire.rbel.md";
    await Deno.writeTextFile(
      document,
      [
        "```rbel code",
        "(namespace nil)",
        "(let line (rbel/read-line rbel/stdin)",
        '  (let value (rbel/capability "read-rbel" line)',
        '    (let reply (rbel/capability "write-rbel" value)',
        "      (unless (= (bel/readall (list reply)) (bel/readall (list line)))",
        "        (error 'different-data))",
        "      (rbel/write-text reply rbel/stdout))))",
        "```",
      ].join("\n"),
    );
    const child = new Deno.Command(
      import.meta.dirname + "/../rbel-log/target/debug/rbel-log",
      {
        args: [":memory:", document],
        stdin: "piped",
        stdout: "piped",
      },
    ).spawn();
    const value = [
      true,
      false,
      null,
      "",
      65536,
      1797552000123,
      "\n你好\r\n🌏",
      { escaped: 'a"b\\c' },
    ];
    const input = child.stdin.getWriter();
    await input.write(new TextEncoder().encode(printData(value) + "\n"));
    await input.close();
    const result = await child.output();
    assert(result.success);
    assert.deepEqual(readData(new TextDecoder().decode(result.stdout)), value);
  } finally {
    await Deno.remove(folder, { recursive: true });
  }
});

Deno.test("Native calls and a Deno reply share one private pipe", async () => {
  const folder = await Deno.makeTempDir();
  try {
    const path = folder + "/private.rbel.md";
    await Deno.writeTextFile(
      path,
      [
        "```rbel code",
        "(namespace nil)",
        "(define-function emit parts",
        '  (rbel/write-text (rbel/capability "write-call" parts) rbel/stdout)',
        "  (rbel/write-text (list \\lf) rbel/stdout))",
        '(emit "ready")',
        '(let request (rbel/capability "read-call" (rbel/read-line rbel/stdin))',
        "  (unless (= request '(\"catalog-read\")) (error 'unexpected-call))",
        '  (emit "conversations" (list 1 "#general" 0 0 "open" 0)))',
        '(emit "result" (rbel/capability "read-value" (rbel/read-line rbel/stdin)))',
        "```",
      ].join("\n"),
    );
    const host = new Deno.Command(
      import.meta.dirname + "/../rbel-log/target/debug/rbel-log",
      { args: [":memory:", path], stdin: "piped", stdout: "piped" },
    ).spawn();
    const reply = ["", [], null, false, true, 1797552000123, { files: [[]] }];
    const writer = host.stdin.getWriter();
    const lines = [storeCommand(["catalog-read"]), printValue(reply), ""];
    await writer.write(new TextEncoder().encode(lines.join("\n")));
    await writer.close();
    const output = await host.output();
    assert(output.success);
    const [ready, catalog, result, end] = new TextDecoder().decode(
      output.stdout,
    ).split("\n");
    assert.equal(ready, "(ready)");
    assert.equal(catalog, '(conversations (1 "#general" 0 0 "open" 0))');
    const fields = [["files", [[]]]];
    assert.deepEqual(readCall(result), ["result", [
      ...reply.slice(0, -1),
      fields,
    ]]);
    assert.equal(end, "");
  } finally {
    await Deno.remove(folder, { recursive: true });
  }
});

Deno.test("A reaction round trip preserves the message, actor and emoji", () => {
  const target = { conversation: 1, message: 5 };
  assert.deepEqual(readRequest(request("r", "read-reactions", target)), [
    "r",
    "reactions",
    [1, 5],
  ]);
  for (const operation of ["add", "remove"]) {
    assert.deepEqual(
      readRequest(request("w", "react", {
        ...target,
        operation,
        emoji: "🫶🏽",
      })),
      ["w", "reactions", [1, 5, operation, "🫶🏽"]],
    );
  }
  for (
    const event of [
      ["reactions", "r", []],
      ["reactions", "r", [["dan", "🫶🏽"]]],
      ["reacted", "w", 17],
      ["reaction-error", "w", "denied"],
    ]
  ) assert.deepEqual(readEvent(printEvent(event)), event);
});
