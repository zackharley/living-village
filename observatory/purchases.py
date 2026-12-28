"""Replay one immediate purchase per village using the live field protocol."""
import json
import subprocess
from field import send


def test_stall(seed):
    with subprocess.Popen(["target/release/village", "field", str(seed), "control"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        for step in [(30,0,1), (150,1,0), (130,0,-1)]:
            view = send(child, *step)
        row = dict(seed=seed, coins=view["coins"], outcome="no offer")
        for action, price, _ in view["actions"]:
            if action != "bread":
                continue
            result = send(child, verb="bread", target=price)
            row.update(price=price, outcome=result["message"])
            if result["journal"]:
                row.update(outcome="bought", **result["journal"][0]["forecast"])
            break
        child.stdin.write(b"quit\n")
        child.stdin.flush()
        assert child.wait(timeout=5) == 0
        return row


if __name__ == "__main__":
    print(json.dumps([test_stall(i) for i in range(200)], indent=2))
