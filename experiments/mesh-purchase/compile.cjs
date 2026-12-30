const fs = require("node:fs");
const solc = require("solc");
const sources = {};
for (const name of ["BEL", "BelSplitter", "BelVouch"]) {
  const file = name + ".sol";
  sources[file] = { content: fs.readFileSync("contracts/" + file, "utf8") };
}
const result = JSON.parse(solc.compile(
  JSON.stringify({
    language: "Solidity",
    sources,
    settings: {
      viaIR: true,
      optimizer: { enabled: true },
      evmVersion: "cancun",
      outputSelection: { "*": { "*": ["abi", "evm.bytecode.object"] } },
    },
  }),
  {
    import(path) {
      if (!path.startsWith("@openzeppelin/contracts/") || path.includes("..")) {
        throw Error(path);
      }
      return { contents: fs.readFileSync("node_modules/" + path, "utf8") };
    },
  },
));
for (const error of result.errors || []) {
  if (error.severity === "error") throw Error(error.formattedMessage);
}
fs.writeFileSync("compiled.json", JSON.stringify(result.contracts));
