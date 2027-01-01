"""Replay player inputs against the same local pipe as Godot."""
import json
import struct
import subprocess


def replay():
    rows = []
    with subprocess.Popen(["target/release/village", "archive-observer"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        for cmd in ["view", "interact 1 give", "interact 0 latch", "interact 2 give",
                    "interact 1 latch", "walk 0", "tick 18", "interact 1 bread"]:
            child.stdin.write(f"0 {cmd}\n".encode())
            child.stdin.flush()
            size, = struct.unpack("<I", child.stdout.read(4))
            state = json.loads(child.stdout.read(size))
            player = state["person"]
            minute = state["time"] % 1440
            rows.append(dict(command=cmd, time=f"{minute//60:02}:{minute%60:02}",
                             place=state["room"], result=state["message"], ok=state["ok"],
                             coins=player["coins"], bread=player["inventory"][0],
                             nearby=[state["cast"][i][0] for i in state["nearby"]]))
        child.stdin.write(b"quit\n")
        child.stdin.flush()
        if child.wait(timeout=5):
            raise RuntimeError("Player replay failed")
    return rows


if __name__ == "__main__":
    print(json.dumps(replay(), indent=2))
