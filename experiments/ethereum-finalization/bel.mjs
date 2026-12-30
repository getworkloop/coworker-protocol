// Synthetic local BEL settlement only. No external RPC or signer configuration.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import solc from "solc";
import {
  AbiCoder,
  ContractFactory,
  getAddress,
  JsonRpcProvider,
  keccak256,
  Signature,
  verifyTypedData,
  Wallet,
  ZeroAddress,
} from "ethers";

const hashes = {
  BEL: "a9968f65b7189c98756e680c15e78c3af03cfda52c961b0252e50626130ba6bf",
  BelSplitter:
    "10e39f80660d2187e98f38040460f3bdc9ff99a42e5f3ab9934aaf86f690fa44",
  BelVouch: "22552763020d9d5a7584a491607629bea2ee30c32db7dce1282090843c53be83",
};
const here = fileURLToPath(new URL(".", import.meta.url));
function compile(zip) {
  const sources = {};
  for (const [name, pin] of Object.entries(hashes)) {
    const data = execFileSync("unzip", [
      "-p",
      zip,
      "mesh-interop-dev-kit/modules/bel-settlement/contracts/src/" + name + ".sol",
    ]);
    assert.equal(
      createHash("sha256").update(data).digest("hex"),
      pin,
      name + " source pin",
    );
    sources[name + ".sol"] = { content: data.toString() };
  }
  const result = JSON.parse(
    solc.compile(
      JSON.stringify({
        language: "Solidity",
        sources,
        settings: {
          viaIR: true,
          optimizer: { enabled: true, runs: 200 },
          evmVersion: "osaka",
          outputSelection: { "*": { "*": ["abi", "evm.bytecode.object"] } },
        },
      }),
      {
        import: (path) => {
          assert(
            path.startsWith("@openzeppelin/contracts/") && !path.includes(".."),
          );
          return {
            contents: readFileSync(join(here, "node_modules", path), "utf8"),
          };
        },
      },
    ),
  );
  const errors = result.errors?.filter((e) => e.severity === "error") ?? [];
  assert(!errors.length, errors.map((e) => e.formattedMessage).join("\n"));
  return Object.fromEntries(
    Object.keys(hashes).map((n) => [n, result.contracts[n + ".sol"][n]]),
  );
}
const chainId = 31337;
const types = {
  ReceiveWithAuthorization: [
    "address from",
    "address to",
    "uint256 value",
    "uint256 validAfter",
    "uint256 validBefore",
    "bytes32 nonce",
  ].map((p) => {
    const [type, name] = p.split(" ");
    return { type, name };
  }),
};
const abi = AbiCoder.defaultAbiCoder();
const address = () => Wallet.createRandom().address;
export function units(bells) {
  assert(typeof bells === "string" || Number.isSafeInteger(bells));
  assert(
    /^[1-9][0-9]{0,69}$/.test(String(bells)),
    "whole positive BEL required",
  );
  return BigInt(bells) * 1000000n;
}
export function nonceFor(splitter, callId, merchant, issuer, acquirer, amount) {
  return keccak256(
    abi.encode([
      "uint256",
      "address",
      "bytes32",
      "address",
      "address",
      "address",
      "uint256",
    ], [chainId, splitter, callId, merchant, issuer, acquirer, amount]),
  );
}

export async function withBel(
  run,
  {
    zip = join(homedir(), "Downloads/mesh-interop-dev-kit.zip"),
    buyer,
  } = {},
) {
  const artifacts = compile(zip);
  const cwd = mkdtempSync(join(tmpdir(), "bel-anvil-"));
  const anvil = spawn(
    join(
      here,
      "node_modules/@foundry-rs/anvil-" + process.platform + "-" +
        process.arch + "/bin/anvil",
    ),
    [
      "--host",
      "127.0.0.1",
      "--port",
      "0",
      "--chain-id",
      String(chainId),
      "--hardfork",
      "osaka",
      "--accounts",
      "0",
    ],
    { cwd, env: { HOME: cwd }, stdio: ["ignore", "pipe", "inherit"] },
  );
  const exited = new Promise((resolve) => {
    anvil.once("exit", resolve);
    anvil.once("error", resolve);
  });
  let provider;
  try {
    const url = await new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => reject(Error("Anvil startup timeout")),
        10000,
      );
      const lines = createInterface({ input: anvil.stdout });
      lines.on("line", (line) => {
        const match = line.match(/Listening on 127\.0\.0\.1:(\d+)/);
        if (match) {
          clearTimeout(timer);
          resolve("http://127.0.0.1:" + match[1]);
        }
      });
      exited.then(() => {
        clearTimeout(timer);
        reject(Error("Anvil exited"));
      });
    });
    provider = new JsonRpcProvider(url, chainId, {
      staticNetwork: true,
      cacheTimeout: -1,
      batchMaxCount: 1,
    });
    const rpc = (method, ...args) => provider.send(method, args);
    assert.equal(Number(await rpc("eth_chainId")), chainId);
    const admin = Wallet.createRandom().connect(provider),
      merchantWallet = Wallet.createRandom().connect(provider);
    const wallet = buyer ? null : Wallet.createRandom();
    const caller = getAddress(buyer ?? wallet.address),
      merchant = merchantWallet.address,
      issuer = address(),
      acquirer = address(),
      treasury = address();
    for (const w of [admin, merchantWallet]) {
      await rpc("anvil_setBalance", w.address, "0x100000000000000000");
    }
    const receipt = async (hash) => {
      for (let i = 0; i < 100; i++) {
        const r = await rpc("eth_getTransactionReceipt", hash);
        if (r) return r;
        await sleep(20);
      }
      throw Error("receipt missing");
    };
    const deployments = [];
    const deploy = async (name, ...args) => {
      const art = artifacts[name];
      const c = await new ContractFactory(
        art.abi,
        "0x" + art.evm.bytecode.object,
        admin,
      ).deploy(...args);
      const r = await receipt(c.deploymentTransaction().hash);
      assert.equal(r.status, "0x1");
      deployments.push({
        name,
        address: c.target,
        tx: r.transactionHash,
        gas: Number(r.gasUsed),
      });
      return c;
    };
    const token = await deploy("BEL", caller, units("1000000000"));
    const split = await deploy("BelSplitter", token.target, treasury);
    const vouch = await deploy("BelVouch", token.target, split.target, 86400);
    const bel = token.target, splitter = split.target;
    assert.equal(await token.decimals(), 6n);
    assert.equal(await split.BEL(), bel);
    assert.equal(await split.PROTOCOL_TREASURY(), treasury);
    const meta = {
      chainId,
      bel,
      splitter,
      vouch: vouch.target,
      caller,
      merchant,
      issuer,
      acquirer,
      treasury,
      deployments,
      rpcUrl: url,
    };
    const domain = {
      name: "Bells",
      version: "1",
      chainId,
      verifyingContract: bel,
    };
    const message = (req) => {
      const { callId, bells, validAfter, validBefore } = req;
      assert(/^0x[\da-f]{64}$/i.test(callId), "bytes32 callId required");
      const i = getAddress(req.issuer ?? issuer),
        a = getAddress(req.acquirer ?? acquirer);
      assert(
        [issuer, ZeroAddress].includes(i) &&
          [issuer, acquirer, ZeroAddress].includes(a),
        "unknown fee recipient",
      );
      const value = units(bells),
        nonce = nonceFor(splitter, callId, merchant, i, a, value);
      assert(
        Number.isSafeInteger(validAfter) && Number.isSafeInteger(validBefore) &&
          validAfter >= 0 && validAfter < validBefore,
      );
      return {
        from: caller,
        to: splitter,
        value,
        validAfter,
        validBefore,
        nonce,
      };
    };
    const sign = async (req) => {
      assert(wallet, "external caller");
      const now = Number(
        (await rpc("eth_getBlockByNumber", "latest", false)).timestamp,
      );
      const q = {
        callId: req.callId,
        bells: req.bells,
        issuer: req.issuer ?? issuer,
        acquirer: req.acquirer ?? acquirer,
        validAfter: req.validAfter ?? now - 1,
        validBefore: req.validBefore ?? now + 300,
      };
      const msg = message(q);
      return {
        ...q,
        caller,
        merchant,
        chainId,
        bel,
        splitter,
        nonce: msg.nonce,
        signature: await wallet.signTypedData(domain, types, msg),
      };
    };
    const encode = async (q) => {
      const msg = message(q);
      for (const k of ["caller", "merchant", "splitter", "bel"]) {
        assert.equal(getAddress(q[k]), meta[k], k);
      }
      assert.equal(q.chainId, chainId);
      assert.equal(q.nonce, msg.nonce, "nonce");
      assert.equal(
        await split.computeAuthorizationNonce(
          q.callId,
          merchant,
          q.issuer,
          q.acquirer,
          msg.value,
        ),
        msg.nonce,
      );
      assert.equal(
        verifyTypedData(domain, types, msg, q.signature),
        caller,
        "wallet",
      );
      const { v, r, s } = Signature.from(q.signature);
      return split.interface.encodeFunctionData("settle", [
        q.callId,
        caller,
        merchant,
        q.issuer,
        q.acquirer,
        msg.value,
        msg.validAfter,
        msg.validBefore,
        v,
        r,
        s,
      ]);
    };
    const verify = async (q, hash) => {
      const input = await encode(q);
      const r = await receipt(hash);
      assert.equal(r.status, "0x1");
      assert.equal(r.transactionHash, hash);
      const tx = await rpc("eth_getTransactionByHash", hash);
      assert.equal(tx.input, input);
      assert.equal(getAddress(tx.to), splitter);
      assert.equal(getAddress(tx.from), merchant);
      assert.equal(Number(tx.chainId), chainId);
      assert.equal(tx.blockHash, r.blockHash);
      const block = await rpc("eth_getBlockByNumber", r.blockNumber, false);
      assert.equal(block.hash, r.blockHash);
      assert.deepEqual(
        block.transactions,
        [hash],
        "expected isolated automine block",
      );
      const events = (c, name) =>
        r.logs.filter((l) => getAddress(l.address) === c.target).map((l) =>
          c.interface.parseLog(l)
        ).filter((e) => e?.name === name);
      const settled = events(split, "Settled"),
        used = events(token, "AuthorizationUsed");
      assert.equal(settled.length, 1);
      assert.equal(used.length, 1);
      assert.deepEqual([...used[0].args], [caller, q.nonce]);
      const { value } = message(q);
      const i = getAddress(q.issuer), a = getAddress(q.acquirer);
      const protocolFee = value * 50n / 10000n,
        issuerFee = i === ZeroAddress ? 0n : value * 150n / 10000n,
        acquirerFee = a === ZeroAddress ? 0n : value * 50n / 10000n;
      const merchantAmount = value - issuerFee - acquirerFee - protocolFee;
      assert.deepEqual([...settled[0].args], [
        q.callId.toLowerCase(),
        caller,
        merchant,
        i,
        a,
        value,
        merchantAmount,
        issuerFee,
        acquirerFee,
        protocolFee,
      ]);
      const before = Number(r.blockNumber) - 1, after = before + 1;
      const deltas = new Map([
        [caller, -value],
        [merchant, merchantAmount],
        [treasury, protocolFee],
        [splitter, 0n],
        [issuer, 0n],
        [acquirer, 0n],
      ]);
      for (const [who, fee] of [[i, issuerFee], [a, acquirerFee]]) {
        if (fee) deltas.set(who, deltas.get(who) + fee);
      }
      for (const [who, expected] of deltas) {
        const bal = (blockTag) => token.balanceOf(who, { blockTag });
        assert.equal(
          await bal(after) - await bal(before),
          expected,
          "balance delta " + who,
        );
      }
      assert.equal(
        await token.authorizationState(caller, q.nonce, { blockTag: before }),
        false,
      );
      assert.equal(
        await token.authorizationState(caller, q.nonce, { blockTag: after }),
        true,
      );
      const gas = BigInt(r.gasUsed) * BigInt(r.effectiveGasPrice);
      const eth = (who, n) => provider.getBalance(who, n);
      assert.equal(
        await eth(merchant, before) - await eth(merchant, after),
        gas,
      );
      assert.equal(await eth(caller, before), 0n);
      assert.equal(await eth(caller, after), 0n);
      return {
        txHash: hash,
        blockHash: r.blockHash,
        blockNumber: after,
        chainId,
        bel,
        splitter,
        callId: q.callId,
        caller,
        merchant,
        issuer: i,
        acquirer: a,
        treasury,
        nonce: q.nonce,
        totalAmount: value,
        merchantAmount,
        issuerFee,
        acquirerFee,
        protocolFee,
        gasUsed: Number(r.gasUsed),
        gasWei: gas,
        gasPayer: merchant,
        inclusion: "local-anvil",
      };
    };
    const submit = async (data) => {
      const tx = await merchantWallet.sendTransaction({
        to: splitter,
        data,
        gasLimit: 500000,
      });
      return receipt(tx.hash);
    };
    const settle = async (q) => {
      const r = await submit(await encode(q));
      assert.equal(r.status, "0x1", "BEL settlement reverted");
      return verify(q, r.transactionHash);
    };
    return await run({
      meta,
      sign,
      settle,
      verify,
      encode,
      submit,
      split,
      token,
      rpc,
    });
  } finally {
    provider?.destroy();
    anvil.kill("SIGTERM");
    await exited;
    rmSync(cwd, { recursive: true, force: true });
  }
}
