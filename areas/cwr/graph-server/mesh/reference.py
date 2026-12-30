"""Load only the reviewed, digest-pinned wallet_auth.py from the supplied archive."""

import hashlib
import importlib.util
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

SHA256 = "ea465b1a9595319d1000b026044981c2318a764609d5cd2e1331a217100ab363"


def load_wallet(path):
    with ZipFile(path) as archive:
        data = archive.read("mesh-interop-dev-kit/modules/mesh/src/mesh/wallet_auth.py")
    if hashlib.sha256(data).hexdigest() != SHA256:
        raise ValueError("Unexpected wallet_auth.py revision")
    with TemporaryDirectory() as temp:
        target = Path(temp, "wallet_auth.py")
        target.write_bytes(data)
        spec = importlib.util.spec_from_file_location("bells_reference_wallet_auth", target)
        module = importlib.util.module_from_spec(spec)
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        return module
