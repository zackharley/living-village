"""Measure market allocation in matched ten-minute queues, then check payroll."""
import json
import subprocess
from collections import Counter

from plane_study import read


def compare(proc, case, seed):
    start = read(proc, f"5 new {seed} {case}")
    at_sale = read(proc, "5 step 5")
    smith = read(proc, "5 step 5")
    carpenter = read(proc, "2 view")
    final = read(proc, "5 step 60")
    plans = [worker["recovery"] for worker in (carpenter, smith)]
    assert sum(p["labour"] for p in plans) <= 1
    # A tools shift produces two units, one exported. The market starts far below capacity.
    delivered = (smith["tool_output"] - start["tool_output"]) // 2
    assert smith["tools"] + sum(p["bought"] for p in plans) <= start["tools"] + delivered
    return {
        "restocked": delivered > 0,
        "seed": seed,
        "first": "smith" if start["cast"][5][3] == 5 else "carpenter",
        "kit": "+".join(job for job, plan in zip(("carpenter", "smith"), plans)
                        if plan["bought"]) or "none",
        "job": {2: "carpenter", 5: "smith", 0: "unclaimed"}.get((smith["last_job"] or [0, 0])[1], "other"),
        "advance": at_sale["advance"] is not None,
        "repaid": final["recovery"]["repaid"] > 0,
        "smith_returned": final["recovery"]["recovered"] > 0,
    }


if __name__ == "__main__":
    with subprocess.Popen(["target/release/village", "archive-observer"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as proc:
        rows = {case: [compare(proc, case, seed) for seed in range(100)]
                for case in ("kit_race", "job_race", "credit", "refused")}
        proc.stdin.write(b"quit\n")
        proc.stdin.flush()
    counts = {case: {k: Counter(row[k] for row in runs) for k in runs[0] if k != "seed"}
              for case, runs in rows.items()}
    print(json.dumps({"counts": counts, "runs": rows}, indent=2))
