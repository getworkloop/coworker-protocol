"""Check the published Bel source and guide in the RBel reference."""
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
for check in ('compare-paul-graham.py', 'check-paul-graham-guide.py'):
    subprocess.run([sys.executable, str(here / check)], check=True)
