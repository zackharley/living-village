"""Compare William's first 90 minutes across three matched placements."""
import json
import subprocess

from plane_study import read

rows = {}
with subprocess.Popen(["target/release/village", "archive-observer"], stdin=subprocess.PIPE,
                      stdout=subprocess.PIPE) as proc:
    for case in ("lost", "missing", "lender"):
        rows[case] = []
        for seed in range(100):
            start = read(proc, f"2 new {seed} {case}")
            plan = read(proc, "2 step 90")["recovery"] or {}
            row = {"seed": seed, "started": bool(start["recovery"])}
            for field in ("recovered", "borrowed", "bought", "labour"):
                row[field] = plan.get(field, 0)
            rows[case].append(row)
    proc.stdin.write(b"quit\n")
    proc.stdin.flush()
counts = {case: {k: sum(bool(row[k]) for row in runs) for k in runs[0] if k != "seed"}
          for case, runs in rows.items()}
print(json.dumps({"seeds_with_action": counts, "runs": rows}, indent=2))
