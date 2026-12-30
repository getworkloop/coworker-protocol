"""In-process fixture for local routes using the kit guard, tab store and MeshDB."""

import base64
import json
import re
import time
from datetime import UTC, datetime

from bel_settlement.config import (
    MerchantEndpointConfig,
    OnUsPolicy,
)
from bel_settlement.config import open_payments_bel_amount as money
from bel_settlement.guard import BelSettlementGuard, SettlementRejectedError
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from eth_account import Account
from fastapi import FastAPI, HTTPException, Request
from fastapi.responses import JSONResponse
from llama_cpp import Llama

from mesh import wallet_auth as wallet
from bel_settlement.eip3009 import SignedBelAuthorization, SignedTabClaim
from bel_settlement.tab_store import SqliteIssuerTabStore
from mesh.db import MeshDB
from mesh.pricing import create_quote
from mesh.hub_jwt import HubJwtAuthority

TARGET = "ramses-gpu"
TOOL = "local-inference/chat_completions"
CALLER = "group-principal:mesh:workloop"
ARGS = {
    "model": "qwen3:1.7b",
    "messages": [{"role": "user", "content": "What is 2+2? Answer with one digit."}],
}
TAB = "off_us_issuer_tab"
DIRECT = "off_us_eip3009"


def canonical(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":")).encode()


def b64(data):
    return base64.urlsafe_b64encode(data).decode().rstrip("=")


def decode(encoded):
    return json.loads(base64.urlsafe_b64decode(encoded + "==="))


def generate(model, args):
    question = args["messages"][0]["content"]
    prompt = f"<|im_start|>user\n{question}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"
    result = model(prompt, max_tokens=8, temperature=0, stop=["\n"])
    return {
        "choices": [
            {"message": {"role": "assistant", "content": result["choices"][0]["text"]}}
        ],
        "usage": result["usage"],
    }


def load_model(path):
    return Llama(
        model_path=path,
        n_ctx=512,
        split_mode=0,
        main_gpu=-1,
        n_gpu_layers=0,
        n_threads=4,
        verbose=False,
    )


class Appliance:
    def __init__(self, evm, model, tab, folder):
        db = MeshDB(folder / "members.sqlite")
        db.ensure_group_principal("mesh:workloop")
        self.app = FastAPI()
        self.hub = Ed25519PrivateKey.generate()
        self.trusted_root = Account.from_key(bytes.fromhex("ab" * 32)).address
        self.route = HubJwtAuthority(folder / "route.pem")
        self.quotes = {}
        self.used = set()
        self.nonces = set()
        self.calls = 0
        self.guard = BelSettlementGuard(
            MerchantEndpointConfig(
                deployment=evm.deployment,
                merchant_address=evm.merchant,
                acquirer_address=evm.acquirer,
                relayer_private_key=evm.relay_key,
                allow_public_402=not tab,
                min_issuer_stake_bels=200 if tab else 0,
                trusted_issuers=(evm.issuer,) if tab else (),
                default_issuer_credit_limit_bels=100,
                on_us=OnUsPolicy(
                    public_key_b64=b64(self.hub.public_key().public_bytes_raw()),
                    expected_issuer="mesh.local",
                    expected_network="fixture",
                    expected_audience=TARGET,
                    groups=(),
                    subjects=("owner",),
                ),
            ),
            client=evm,
            tab_store=SqliteIssuerTabStore(folder / "tabs.sqlite"),
        )

        @self.app.get("/.well-known/mesh-node.json")
        def discover():
            return {
                "target": TARGET,
                "pricing": {TOOL: {"model": "fixed", "unit_price_bels": 100}},
                "settlement": self.guard.manifest_settlement_block(),
            }

        @self.app.post("/m/workloop/v1/quotes")
        def quote(body: dict):
            if body != {"target": TARGET, "tool": TOOL, "args": ARGS}:
                raise HTTPException(403)
            # Synthetic upstream offer. Kit pricing persists and signs the local quote.
            offer = dict(debitAmount=money(100), tariffId="fixture",
                         pricingModel="fixed", scheme="exact")
            q = create_quote(db, self.route, caller_email=CALLER, target_node=TARGET,
                             tool_name=TOOL, args=ARGS, remote_quote=offer)
            self.quotes[q["id"]] = q
            return {"ok": True, **q}

        @self.app.post("/fixture/call")
        def call(request: Request, body: dict):
            auth = request.headers.get("authorization", "")
            owner = not auth.startswith("Bearer eip712.")
            if not owner:
                verified = wallet.verify_delegation_chain(
                    auth.removeprefix("Bearer "),
                    root_wallets={self.trusted_root},
                    expected_audiences={"mesh.local"},
                )
                if (
                    verified.chain_id != 421614
                    or bool(verified.chain) == tab
                    or verified.nonce in self.nonces
                ):
                    raise HTTPException(403)
                member, kind = wallet.resolve_delegated_member(
                    db, slug="workloop", verified=verified
                )
                if (
                    not member
                    or member["email"] != CALLER
                    or kind != ("eip712-peer-root" if tab else "eip712-delegated")
                ):
                    raise HTTPException(403)
                self.nonces.add(verified.nonce)
            if (
                body.get("args") != ARGS
                or body.get("target") != TARGET
                or body.get("tool") != TOOL
            ):
                raise HTTPException(403)
            qid = body.get("quote_id")
            if not owner:
                quote = self.quotes.get(qid)
                if not quote or datetime.fromisoformat(
                    quote["expiresAt"]
                ) <= datetime.now(UTC):
                    raise HTTPException(403)
                if qid in self.used:
                    raise HTTPException(409)
            cid = body["requestId"]
            if not isinstance(cid, str) or not re.fullmatch("0x[0-9a-f]{64}", cid):
                raise HTTPException(403)
            # Guard does not compare payment call IDs. Bind the local fixture explicitly.
            for name, cls, field in [
                ("X-Bel-Issuer-Tab", SignedTabClaim, "tab_id"),
                ("Payment-Signature", SignedBelAuthorization, "call_id"),
            ]:
                if name in request.headers and (
                    owner
                    or getattr(cls.from_header_value(request.headers[name]), field)
                    != cid
                ):
                    raise HTTPException(403)
            try:
                decision = self.guard.authorize_request(
                    request, price_bels=100, call_id=cid
                )
            except SettlementRejectedError as exc:
                return exc.to_response()
            if not owner:
                self.used.add(qid)
            self.calls += 1
            return JSONResponse(
                generate(model, body["args"]),
                headers={"Payment-Receipt": decision.payment_receipt_header()},
            )

    def owner_header(self):
        claims = {
            "iss": "mesh.local",
            "net": "fixture",
            "sub": "owner",
            "aud": TARGET,
            "exp": int(time.time()) + 60,
        }
        raw = b64(canonical({"alg": "EdDSA"})) + "." + b64(canonical(claims))
        return "Bearer " + raw + "." + b64(self.hub.sign(raw.encode()))
