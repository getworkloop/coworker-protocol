from pathlib import Path
p=Path('/tmp/rbel-reduce-compilation-trial')
s=Path('/tmp/rbel-cold-index-trial/real-screen.py').read_text();a=s.index('frozen = json.loads');b=s.index('assert digest(candidate) !=',a);s=s[:a]+'''frozen = json.loads((ROOT / "frozen-source.json").read_text())
for name, sha in frozen.items():
    assert digest(SOURCE / name) == sha
'''+s[b:];p.joinpath('real-screen.py').write_text(s)
