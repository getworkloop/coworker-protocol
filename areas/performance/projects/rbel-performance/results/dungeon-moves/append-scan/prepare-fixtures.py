from pathlib import Path
import re
p=Path(__file__).resolve().parent

def fixture(name,length,calls):
    prefix="'("+' '.join(['item']*length)+')'
    expected='('+' '.join(['item']*length+['tail'])+')'
    return f'```rbel id={name} example timing=closure calls={calls}\n(append {prefix} \'(tail))\n=> {expected}\n```\n'
(p/'primary.rbel.md').write_text('# Prepared original private append: 31-cell prefix and supplied tail\n\n'+fixture('append-prefix-31',31,100))
controls='# Prepared append scan boundary controls\n\n'
for n,calls in [(12,100),(13,100),(512,3),(513,3)]:controls+=fixture(f'append-prefix-{n}',n,calls)+'\n'
(p/'controls.rbel.md').write_text(controls)
source=Path('areas/rbel/benchmark.rbel.md').read_text()
setup=re.search(r'```rbel code\n\(set bench/refs.*?```',source,re.S).group()+'\n\n'+re.search(r'```rbel code\n\(set bench/inc-seven.*?```',source,re.S).group()
secondary='# Exact official secondary cases with prepared input definitions\n\n'+setup+'\n\n'
for name in ['increment-seven-dynamic','increment-thirty-one-dynamic','len-eight-symbols-dynamic']:
    secondary+=re.search(r'```rbel id='+name+r'\b[^\n]*\n.*?```',source,re.S).group()+'\n\n'
(p/'secondary.rbel.md').write_text(secondary)
