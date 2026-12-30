"""Use the same pinned private kit as the purchase test."""
from pathlib import Path
import sys
import tempfile


def load(path: Path):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "mesh-purchase"))
    from stage import stage

    with tempfile.TemporaryDirectory() as root:
        stage(path, Path(root))
        sys.path.insert(0, root)
        try:
            from mesh import wallet_auth
            from bel_settlement.guard import SettlementDecision
        finally:
            sys.path.pop(0)
        return wallet_auth, SettlementDecision
