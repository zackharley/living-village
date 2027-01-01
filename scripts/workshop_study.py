"""Compare the first response across 100 paired workshop incidents."""
import json
import subprocess
from collections import Counter

def request(proc, cmd):
    proc.stdin.write(f"2 {cmd}\n".encode())
    proc.stdin.flush()
    size = int.from_bytes(proc.stdout.read(4), "little")
    if not 0 < size < 2_000_000:
        raise RuntimeError("Observer stream ended")
    view = json.loads(proc.stdout.read(size))
    assert view["ok"], view["message"]
    return view

counts = {"open": Counter(), "shut": Counter()}
changed = 0
with subprocess.Popen(["target/release/village", "archive-observer"], stdin=subprocess.PIPE,
                      stdout=subprocess.PIPE) as proc:
    for seed in range(100):
        first = request(proc, f"new {seed} witness")
        second = request(proc, f"new {seed} shut")
        assert first["person"]["beliefs"][0]["via"] == "sight"
        assert second["situation"]["noise"] and not second["person"]["beliefs"]
        choices = [v["situation"]["response"]["choice"] for v in (first, second)]
        for label, choice in zip(counts, choices):
            counts[label][choice] += 1
        changed += choices[0] != choices[1]
    proc.stdin.write(b"quit\n")
    proc.stdin.flush()
print(json.dumps(dict(seeds="0..99", changed=changed, first_response=counts), indent=2))
