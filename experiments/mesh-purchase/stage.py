"""Stage reviewed kit modules unchanged in a fresh private test directory."""
import hashlib
import io
import sys
import zipfile
from pathlib import Path

PIN = "784d37ae5edf1b8fc33758ae7eb3e69bb5d8ecaec8098c7873eda919fd51f87d"


def stage(path, root):
    data = Path(path).read_bytes()
    if hashlib.sha256(data).hexdigest() != PIN:
        raise ValueError("Review changed kit before running")
    groups = [
        ("mesh/src/mesh", "mesh", ["db.py", "ledger.py", "receipts.py", "hub_jwt.py", "pricing.py", "wallet_auth.py"]),
        ("bel-settlement/src/bel_settlement", "bel_settlement", [
            "__init__.py", "config.py", "contracts.py", "eip3009.py", "guard.py", "tab_store.py",
        ]),
        ("bel-settlement/contracts/src", "contracts", ["BEL.sol", "BelSplitter.sol", "BelVouch.sol"]),
    ]
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for src, dest, files in groups:
            folder = root / dest
            folder.mkdir(mode=0o700)
            for name in files:
                data = archive.read(f"mesh-interop-dev-kit/modules/{src}/{name}")
                (folder / name).write_bytes(data)
    (root / "mesh/__init__.py").touch()


if __name__ == "__main__":
    stage(sys.argv[1], Path.cwd())
