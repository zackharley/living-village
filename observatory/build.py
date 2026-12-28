"""Build the offline reading room and GitHub report from the checked-out engine."""
import sys
import base64
import csv
import json
import statistics
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
import os
os.chdir(root)
out = Path("observatory")
version = (out / "milestone").read_text().strip()
results = Path("results") / version
results.mkdir(exist_ok=True)


def run(*args):
    return subprocess.check_output(args)


subprocess.run(["cargo", "build", "--release", "--locked"], check=True)
book = run("target/release/village", "chronicle", "7", "7")
runs = run("cargo", "run", "--locked", "--release", "--example", "observatory")
rows = list(csv.DictReader(runs.decode().splitlines()))
assert len(rows) == 1200
data = {}
for seed in [6, 7]:
    data[seed] = {"cast": json.loads(Path(f"target/cast-{seed}").read_text())}
    for case in ["trust", "buffer"]:
        data[seed][case] = [list(map(json.loads, Path(f"target/actions-{seed}-{case}-{side}").read_text().splitlines()))
                            for side in range(2)]

# Human-authored stories must be reviewed if their underlying observations change.
import hashlib
evidence = [data[6]["cast"], [[r for r in turns if r[0] <= 2257 and
             (r[1] in (2, 5, 22, 38) or r[3] != r[4])] for turns in data[6]["trust"]],
            [r["ever_activity"] for r in rows if r["seed"] == "6" and
             r["hour"] == "720" and r["case"] in ("trust", "buffer")]]
digest = hashlib.sha256(json.dumps(evidence).encode()).hexdigest()
if digest != (out / "reviewed.sha256").read_text().strip():
    sys.exit(f"Review the market stories against the new logs before updating reviewed.sha256 to {digest}")

summary = []
for case, title in [("trust", "Normal market"), ("buffer", "Bread reserve"), ("murder", "Witnessed murder")]:
    group = [int(r["ever_activity"]) for r in rows if r["case"] == case and r["hour"] == "720"]
    assert len(group) == 100
    summary.append([title, statistics.mean(group), statistics.median(group), max(group)])

# Match a villager at the same minute across the two queues.
a, b = data[6]["trust"]
lookup = {(r[0], r[1]): r for r in b}
pair = next(((r, lookup[r[0], r[1]]) for r in a if "stall empty" in r[2]
             and "Bought bread" in lookup.get((r[0], r[1]), [0, 0, ""])[2]), None)
story = []
if pair:
    t, person = pair[0][:2]
    for side, turns in enumerate([a, b]):
        prior = [r for r in turns if r[0] < t and r[3] != r[4]]
        for r in prior[-1:] + [r for r in turns if r[0] >= t and r[1] == person][:4]:
            m, i, action, before, after, coins, paid, hungry, fed, place = r
            story.append([["Advance", "Refusal"][side], f"{180+m//1440} · {m//60%24:02}:{m%60:02}",
                          data[6]["cast"][i], action, f"{before} → {after}", f"{coins} → {paid}", f"{hungry} → {fed}"])


def table(columns, items):
    return "\n".join("| " + " | ".join(map(str, row)) + " |" for row in [columns, ["---"]*len(columns), *items])


report = f"""# Village Observatory · {version.upper()}

[Download the interactive Observatory](../Observatory.html) using **Download raw file**. Open the saved HTML in a browser. It includes the seed 7 Chronicle, the 30-day action logs for seeds 6 and 7 and the 100-seed comparisons. Everything runs offline.

## When the stall runs out · Seed 6

Margaret’s trust in the smith changes from 59 to 60. At 60 she lends one coin. Follow the last change in bread stock before the first matched sale and failed purchase, then compare the same villager’s next three turns. Times use village days and a 24-hour clock.

{table(["Branch","Day · time","Villager","Action","Loaves","Coins","Hunger"],story) if story else "No matching sale and empty stall in this edition."}

## How far did changes spread?

{table(["Comparison","Mean","Median","Maximum"],summary)}

Each count covers distinct bystanders whose activity, destination or location differed at least once across 720 hourly samples. The trust comparisons exclude the player, lender and both applicants (46 bystanders). The murder comparison excludes the player and victim (48). The reserve raises market stock to at least 150 before each hour, changing both availability and prices. These are controlled scenarios. Timing differences count and do not establish lasting hardship.

[All samples at 1 hour and 1, 7 and 30 days](../{results}/runs.csv) · [How to reproduce](guide.md)

## Research library

"""
docs = sorted(Path("docs").glob("*.md"))
for p in docs:
    report += f"- [{p.read_text().splitlines()[0].lstrip('# ')}](../{p})\n"
report += "\n## Data by milestone\n\n"

files = sorted({p for p in Path("results").glob("m*/*") if p.is_file()} | {results / "runs.csv"})
for p in files:
    report += f"- [{p.parent.name} · {p.name}](../{p})\n"
art = "<svg " + book.decode().split("<svg ",1)[1].split("</svg>",1)[0] + "</svg>"
payload = dict(art=art, data=data, summary=summary, story=story, version=version.upper(), rows=rows,
               book=base64.b64encode(book).decode(), docs={str(p):p.read_text() for p in docs},
               files={str(p):base64.b64encode(runs if p==results/"runs.csv" else p.read_bytes()).decode() for p in files})
html = (out / "template.html").read_text().replace("/*DATA*/",json.dumps(payload, ensure_ascii=False, separators=(",",":")).replace("<",r"\u003c"))
outputs = {
    Path("Village-Chronicle.html"): book,
    results / "runs.csv": runs,
    out / "README.md": report.encode(),
    Path("Observatory.html"): html.encode(),
}
for path, content in outputs.items():
    if "--check" in sys.argv:
        if not path.exists() or path.read_bytes() != content:
            sys.exit(f"Stale {path}. Run python3 observatory/build.py")
    else:
        path.write_bytes(content)
