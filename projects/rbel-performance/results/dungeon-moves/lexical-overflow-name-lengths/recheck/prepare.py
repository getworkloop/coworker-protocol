import re
from pathlib import Path
import sys

root = Path(__file__).resolve().parent
revision = Path(sys.argv[1])
name = 'benchmark-0-micro.rbel.md'
source = (revision/'areas/rbel'/name).read_text()
cases = {
    'private-and-transformer-two': 50000,
    'append-prefix-512': 512,
    'launch-destructure': 20000,
    'bel-add-fractions': 2000,
    'bel-format-integer': 4000,
    'bel-format-fraction': 4000,
}
additions = []
for case, calls in cases.items():
    pattern = rf'(^```rbel id={re.escape(case)}[^\n]*\n)(.*?^```$)'
    (match,) = re.finditer(pattern, source, flags=re.M | re.S)
    header, content = match.groups()
    header = re.sub(r'\s+calls=\d+\b', '', header.rstrip())
    header = header.replace(f'id={case} ', f'id={case}-long ')
    additions.append(f'{header} calls={calls}\n{content}')
(root/name).write_text(source+'\n'+'\n\n'.join(additions)+'\n')
