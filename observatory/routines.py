"""Group the Rust audit by pattern and replay only the most extreme cases."""
import csv
import io
import json
import statistics
import subprocess

RULES = dict(suppressed=1, longest_fast=2880, max_retries=20, sleep=21600,
             high_hunger=14400, longest_stay=1440, retries=1)
METRICS = [*RULES, "work", "waiting", "travel", "visit", "other", "meals",
           "misses", "zero_cash", "delays", "poor", "empty", "recovery_meals"]


def summarize(rows):
    def stats(key):
        values = sorted(r[key] for r in rows)
        flagged = [r for r in rows if r[key] >= RULES.get(key, 1)]
        return dict(median=statistics.median(values), p95=values[(95*len(values)-1)//100],
                    maximum=values[-1], total=sum(values), people=len(flagged),
                    villages=len({r["seed"] for r in flagged}),
                    carpenters=sum(r["job"] == 1 for r in flagged))
    return dict(n=len(rows), carpenters=sum(r["job"] == 1 for r in rows),
                turns=sum(r["turns"] for r in rows),
                metrics={key: stats(key) for key in METRICS})


def example(rows, metric):
    r = max(rows, key=lambda x: x[metric])
    if r[metric] < RULES[metric]:
        return None
    raw = subprocess.check_output(["target/release/examples/routines", str(r["seed"]), str(r["id"])])
    turns = list(map(json.loads, raw.splitlines()))
    if metric == "suppressed":
        evidence = [t for t in turns if t["decision"] and t["hunger"] >= 120 and t["bread"] == 0
                    and t["stress"] > 82 and t["scores"][1] == 0 and t["stock"] > 0
                    and t["coins"] >= t["price"]]
        assert len(evidence) == r[metric]
    elif metric == "longest_fast":
        end = r["fast_end"]
        evidence = [t for t in turns if end-r[metric] <= t["minute"] <= end and
                    (t["action"] in ("eat", "no food", "work", "market labour") or t["before"] > t["hunger"]
                     or (t["decision"] and t["coins"] >= t["price"] and t["hunger"] >= 120))]
    elif metric == "max_retries":
        evidence = [t for t in turns if t["minute"] <= r["retry_end"] and
                    t["action"] in ("waiting for bench", "waiting for work")][-r[metric]:]
    elif metric == "sleep":
        evidence = [t for t in turns if t["minute"] < 1440]
    else:
        evidence = [t for t in turns if t["action"] in ("eat", "no food") or t["before"] > t["hunger"]]
    assert len(turns) == r["turns"]
    keep = evidence if len(evidence) <= 24 else evidence[:12]+evidence[-12:]
    return dict(record=r, name=turns[0]["name"], turns=keep, omitted=len(turns)-len(keep),
                skipped_middle=len(evidence)-len(keep))


def analyze(lines):
    rows = [[], []]
    for physical, village in map(json.loads, lines):
        assert len(village) == 49
        rows[physical].extend(village)
    for group in rows:
        assert [(r["seed"], r["id"]) for r in group] == [(s,i) for s in range(200) for i in range(1,50)]
    report = dict(legacy=summarize(rows[0]), current=summarize(rows[1]), thresholds=RULES,
                  examples={k: example(rows[1], k) for k in RULES})
    csvfile = io.StringIO()
    writer = csv.DictWriter(csvfile, fieldnames=["model", *rows[0][0]], lineterminator="\n")
    writer.writeheader()
    for name, group in zip(["legacy","current"],rows):
        writer.writerows(dict(model=name, **r) for r in group)
    return json.dumps(report, indent=2).encode(), csvfile.getvalue().encode()
