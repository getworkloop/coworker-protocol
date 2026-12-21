import { strict as assert } from "node:assert";
import { printData, readData } from "./wire.ts";
import {
  printEvent,
  readEvent,
  readRequest,
  request,
} from "./graph_protocol.ts";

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
