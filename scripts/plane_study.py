"""Hold player travel constant. Vary whether the plane leaves the workshop."""
import json
import subprocess
from statistics import mean


def read(proc, cmd):
    proc.stdin.write((cmd + "\n").encode())
    proc.stdin.flush()
    size = int.from_bytes(proc.stdout.read(4), "little")
    assert 0 < size < 2_000_000
    state = json.loads(proc.stdout.read(size))
    assert state["ok"], (cmd, state["message"])
    return state


def compare(proc, seed):
    village = read(proc, f"1 new {seed} control")
    market = next(i for i, c in enumerate(village["cast"])
                  if c[1] == 0 and c[2] is None)
    read(proc, "1 return")
    read(proc, "1 save 0")
    row = {"seed": seed}
    for branch in ["available", "removed", "recovered"]:
        read(proc, "1 load 0")
        if branch != "available":
            read(proc, "0 pickup")
        if branch == "recovered":
            read(proc, "0 return")
        read(proc, f"{market} go")
        # End exactly seven days after the initial fork in every branch.
        end = read(proc, f"1 step {7*1440 - village['roads'][1]}")
        assert end["time"] == village["time"] + 7*1440
        row[branch] = end["boards"] - village["boards"]
    assert row["available"] == row["recovered"]
    if "recovery" not in village:  # Pre-M17 engines require the original plane.
        assert row["removed"] == 0
    return row


if __name__ == "__main__":
    with subprocess.Popen(["target/release/village", "archive-observer"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as proc:
        rows = [compare(proc, seed) for seed in range(100)]
        proc.stdin.write(b"quit\n")
        proc.stdin.flush()
    averages = {k: mean(row[k] for row in rows)
                for k in ("available", "removed", "recovered")}
    print(json.dumps({"mean_boards_in_seven_days": averages, "runs": rows}, indent=2))
