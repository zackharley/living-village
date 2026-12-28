"""Reproduce a physical session through the same fixed-step input pipe as Godot."""
import json
import struct
import subprocess


def send(child, frames=0, x=0, z=0, run=False, verb="", target=0):
    line = json.dumps([frames, x, z, run, verb, target])
    child.stdin.write((line+"\n").encode())
    child.stdin.flush()
    size, = struct.unpack("<I", child.stdout.read(4))
    return json.loads(child.stdout.read(size))


def observe(p):
    import math
    from collections import Counter
    first = send(p)["cast"]
    moved, changed = set(), set()
    samples = []
    for minute in range(1, 61):
        cast = send(p, 300)["cast"]
        for i, (a, b) in enumerate(zip(first, cast)):
            if i and math.dist(a[1:3], b[1:3]) > .3:
                moved.add(i)
            if i and a[3] != b[3]:
                changed.add(i)
        if minute in (1, 5, 18, 60):
            samples.append(dict(minutes=minute, moved=len(moved), changed=len(changed),
                                activities=Counter(b[3] for b in cast[1:]),
                                stationary=[a[0] for i,a in enumerate(first) if i and i not in moved]))
    return samples


def compare(seed, verb, target):
    with subprocess.Popen(["target/release/village", "field", str(seed), "control"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as p:
        if verb == "bread":
            for action in [(30,0,1), (150,1,0), (130,0,-1)]:
                state = send(p, *action)
            target = next(i for v,i,_ in state["actions"] if v=="bread")
        start = send(p, verb=verb, target=target)["journal"][0]
        # Stay put for a day. Check the running comparison against the forecast.
        for _ in range(120):
            end = send(p, 3600)["journal"][0]
        assert start["forecast"] == end["live"]
        p.stdin.write(b"quit\n")
        p.stdin.flush()
        assert p.wait(timeout=5) == 0
        return dict(seed=seed, **end)


def trial():
    with subprocess.Popen(["target/release/village", "field", "7", "control"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as p:
        rows = []
        for action in [(), (30,0,1), (150,1,0), (130,0,-1), (0,0,0,False,"bread",1)]:
            s = send(p, *action)
            rows.append(dict(input=action, position=[round(v,3) for v in s["cast"][0][1:3]],
                             place=s["place"], seconds=s["seconds"], coins=s["coins"],
                             bread=s["bread"], outcome=s["message"]))
        assert rows[-1]["bread"] == rows[0]["bread"] + 1
        p.stdin.write(b"quit\n")
        p.stdin.flush()
        assert p.wait(timeout=5) == 0
    with subprocess.Popen(["target/release/village", "field", "7", "control"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as p:
        samples = observe(p)
        p.stdin.write(b"quit\n")
        p.stdin.flush()
        assert p.wait(timeout=5) == 0
    return {"walk": rows, "watch": samples,
            "gift": compare(7, "give", 1), "plenty": compare(7, "bread", 1),
            "scarce": compare(48, "bread", 3)}


if __name__ == "__main__":
    print(json.dumps(trial(), indent=2))
