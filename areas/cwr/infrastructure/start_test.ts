import { endpoint } from "./start.ts";

Deno.test("loopback defaults, ephemeral ports and the IAP contract", () => {
  for (
    const [args, host, port] of [
      [[], "127.0.0.1", "8142"],
      [["0"], "127.0.0.1", "0"],
      [["65535"], "127.0.0.1", "65535"],
      ...["10.1.2.3", "172.16.0.1", "172.31.1.2", "192.168.0.1"].map(
        (ip): [string[], string, string] => [["--private", ip], ip, "18400"],
      ),
    ] as [string[], string, string][]
  ) {
    const [actual, number] = endpoint(args, [host]);
    if (actual !== host || number !== port) throw Error("wrong endpoint");
  }
});

Deno.test("reject wildcard, public, unassigned, malformed and ambiguous endpoints", () => {
  const invalid = [
    "0.0.0.0",
    "::",
    "localhost",
    "127.0.0.1",
    "8.8.8.8",
    "169.254.0.1",
    "172.15.0.1",
    "172.32.0.1",
    "10.0.0.256",
    "10.00.0.1",
    "10.1",
    "10.1.2.3/24",
  ];
  for (
    const args of [
      ...invalid.map((ip) => ["--private", ip]),
      ["--private", "10.0.0.5"],
      ["--private", "10.0.0.1", "80"],
      ["--private"],
      ["--assistant"],
      ["65536"],
      ["-1"],
      ["1e2"],
      [""],
    ]
  ) {
    try {
      endpoint(args, [...invalid, "10.0.0.1"]);
    } catch {
      continue;
    }
    throw Error("accepted " + args.join(" "));
  }
});
