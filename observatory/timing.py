"""Run the seed 7 walk at four rates using synthetic quarter-second updates."""
import json
import struct
import subprocess


def send(child, command):
    child.stdin.write(f"0 {command}\n".encode())
    child.stdin.flush()
    size, = struct.unpack("<I", child.stdout.read(4))
    view = json.loads(child.stdout.read(size))
    assert view["ok"], view["message"]
    return view


def compare():
    rows = []
    reference = None
    with subprocess.Popen(["target/release/village", "archive-observer"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        for speed in (1, 12, 60, 120):
            send(child, "new 7 control")
            start = send(child, "pulse 1800")
            view = send(child, "walk 0")
            steps = 0
            while view["remaining"] is not None:
                view = send(child, f"pulse {speed * 15}")
                steps += 1
                assert steps <= 4320
            assert view["time"] == start["time"] + 18 and view["phase"] == 1800
            if reference is None:
                reference = view
            assert view == reference
            rows.append(dict(speed=speed, updates=steps, seconds=steps / 4,
                             arrival="10:18:30", place=view["room"],
                             changes=[dict(name=b[0], before=a[6], after=b[6])
                                      for a, b in zip(start["cast"][1:], view["cast"][1:])
                                      if a[6] != b[6]]))
        child.stdin.write(b"quit\n")
        child.stdin.flush()
        assert child.wait(timeout=5) == 0
    return rows


if __name__ == "__main__":
    print(json.dumps(compare(), indent=2))
