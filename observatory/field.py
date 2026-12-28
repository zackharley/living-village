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
    return {"walk": rows}


if __name__ == "__main__":
    print(json.dumps(trial(), indent=2))
