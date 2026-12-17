import json
import subprocess
import sys
import time

baseline, candidate, document, pairs, output = sys.argv[1:]
rows = []
for pair in range(int(pairs)):
    order = [("baseline", baseline), ("candidate", candidate)]
    if pair % 2:
        order.reverse()
    for label, binary in order:
        result = subprocess.run([binary, "--benchmark", document], text=True,
                                capture_output=True, check=True)
        values = dict(line.split() for line in result.stdout.splitlines())
        rows.append({"pair": pair + 1, "label": label, "binary": binary,
                     "time_ns": time.time_ns(), "values": values,
                     "stderr": result.stderr})
        with open(output, "w") as target:
            json.dump(rows, target, indent=2)
