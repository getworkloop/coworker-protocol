import re
from pathlib import Path
import sys

root=Path(__file__).resolve().parent
source=(Path(sys.argv[1])/'areas/rbel/benchmark-0-micro.rbel.md').read_text()
cases={'bel-append-eight':30000,'append-prefix-512':512}
additions=[]
for name,calls in cases.items():
    pattern = rf'(^```rbel id={re.escape(name)}[^\n]*\n)(.*?^```$)'
    (match,) = re.finditer(pattern,source,flags=re.M|re.S)
    header,content=match.groups()
    header=re.sub(r'\s+calls=\d+\b','',header.rstrip()).replace(f'id={name} ',f'id={name}-long ')
    additions.append(f'{header} calls={calls}\n{content}')
(root/'benchmark-0-micro.rbel.md').write_text(source+'\n'+'\n\n'.join(additions)+'\n')
