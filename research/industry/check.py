"""Regenerate the income experiments without changing the reviewed evidence."""
import csv
import subprocess
from pathlib import Path

here = Path(__file__).resolve().parent


def read(name):
    with (here / name).open() as f:
        return list(csv.DictReader(f))


def check(name, example, *args):
    fresh = subprocess.check_output(
        ["cargo", "run", "--release", "--locked", "--example", example, "--", *args],
        cwd=here.parents[1],
    )
    if fresh != (here / name).read_bytes():
        raise SystemExit(f"Review changed evidence in {name}")


def compare():
    trials = read("circulation.csv") + read("prices.csv")
    homes = read("purses.csv")
    index = {(r["seed"], r["bid"], r["day"], r["arm"]): r for r in trials}
    assert len(index) == len(trials)
    assert len({(s, b, a) for s, b, _, a in index}) == 297
    assert len(homes) == 176
    for row in read("replay.csv"):
        base = index[row["seed"], row["board_price"], row["elapsed_days"], "Base"]
        for key, old in [("alive", "alive"), ("bread", "market_bread"), ("treasury", "treasury")]:
            assert base[key] == row[old]
    for row in homes:
        if row["shared"] == "false":
            assert row["alive"] == index[row["seed"], row["bid"], row["day"], "Base"]["alive"]
        assert int(row["balance"]) == int(row["deposits"]) - int(row["draws"])
    for row in trials:
        if row["arm"] in ("Ten", "Twenty", "Thirty", "Dividend"):
            assert row["extra_rent"] == row["transfers"]
        if row["day"] == "360" and row["arm"] in ("Ten", "TenWithoutPayout"):
            assert int(row["board_revenue"]) <= 361 * 10 * int(row["bid"])
    print("Matched controls and transfer checks passed")


if __name__ == "__main__":
    compare()
    check("circulation.csv", "circulation")
    check("prices.csv", "circulation", "prices")
    check("purses.csv", "house_purse")
    check("households.csv", "households")
    rows = read("households.csv")
    assert len(rows) == 4 * 22 * 4
    base = {(r["seed"], r["board_price"]): r for r in read("replay.csv")
            if r["elapsed_days"] == "180"}
    for r in rows:
        assert sum(int(r[k]) for k in ("alive", "starved", "killed")) == 49
        if r["policy"] == "Individual" and r["day"] == "180":
            assert r["alive"] == base[r["seed"], r["bid"]]["alive"]
    check("services.csv", "services")
    paired = {(r["seed"], r["bid"], r["day"]): r for r in rows
              if r["policy"] == "Target"}
    services = read("services.csv")
    assert len(services) == 5 * 22 * 3
    for r in services:
        assert int(r["ordered"]) == sum(int(r[k]) for k in
            ("refunded", "service_pay", "service_imports", "escrow"))
        if r["arm"] == "off":
            control = paired[r["seed"], r["bid"], r["day"]]
            assert r["alive"] == control["alive"]
            assert r["bread"] == control["purchases"]
    check("ownership.csv", "ownership")
    titles = read("ownership.csv")
    controls = {(r["seed"], r["bid"]): r for r in services
                if r["arm"] == "standard" and r["day"] == "180"}
    assert len({(r["seed"], r["bid"], r["arm"], r["day"]) for r in titles}) == 275 * 4
    for r in titles:
        assert sum(int(r[k]) for k in ("alive", "natural_deaths", "killed", "induced")) == 49
        if r["arm"] == "b7" and r["day"] == "180":
            control = controls[r["seed"], r["bid"]]
            assert r["alive"] == control["alive"]
            assert r["earned"] == control["earned"]
        if r["arm"] in ("retained", "no_public", "shock_private"):
            assert r["public_openings"] == "0"
