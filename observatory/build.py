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
results = Path("results/m32")
current = Path("results/m60")
latest = Path("results/m61")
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

cases = json.loads(run("cargo", "run", "--locked", "--release", "--example", "investigate"))
assert len(cases) == 100
review = [cases[6]["people"], cases[69]["people"]]
signature = hashlib.sha256(json.dumps(review, sort_keys=True).encode()).hexdigest()
if signature != (out / "investigation.sha256").read_text().strip():
    sys.exit(f"Review the replay stories for Peter, Hugh, Thomas and Edith before accepting {signature}")
resources = ["Normal market", "Extra tools", "Extra bread", "Both", "Small bread reserve", "Small tool reserve"]
study = []
csv_rows = ["seed,supply,routines,outsiders_who_bought_tools,outsiders_who_bought_bread"]
for v in cases:
    assert len(v["people"]) == 46
    observed = sum(bool(p["checks"]) for p in v["people"])
    assert observed == v["studies"][0][1] == int(next(r["ever_activity"] for r in rows
        if r["case"] == "trust" and int(r["seed"]) == v["seed"] and r["hour"] == "720"))
    for condition in v["studies"]:
        csv_rows.append(",".join(map(str, [v["seed"], *condition])))
for k, label in enumerate(resources):
    study.append([label, *[statistics.mean(v["studies"][k][i] for v in cases) for i in (1, 2, 3)]])
audit = run("cargo", "run", "--locked", "--release", "--example", "audit")
if hashlib.sha256(audit).hexdigest() != (out / "audit.sha256").read_text().strip():
    sys.exit("Review the behaviour stories and audit examples before updating audit.sha256")
visit = run(sys.executable, "observatory/interaction.py")
if hashlib.sha256(visit).hexdigest() != (out / "interaction.sha256").read_text().strip():
    sys.exit("Review the workshop visit before updating interaction.sha256")
timing = run(sys.executable, "observatory/timing.py")
if hashlib.sha256(timing).hexdigest() != (out / "timing.sha256").read_text().strip():
    sys.exit("Review the clock story before updating timing.sha256")
# Frozen input studies use the retired field protocol at tag m111.
field = (current / "field.json").read_bytes()
if hashlib.sha256(field).hexdigest() != (out / "field.sha256").read_text().strip():
    sys.exit("Review the playable stories against observatory/field.py before updating field.sha256")
sys.dont_write_bytecode = True
from routines import analyze
routines, people = analyze(run("cargo", "run", "--release", "--locked", "--example", "routines").splitlines())
purchases = (current / "purchases.json").read_bytes()
if hashlib.sha256(routines + people + purchases).hexdigest() != (out / "routines.sha256").read_text().strip():
    sys.exit("Review the routine outliers, purchases and personal records before updating routines.sha256")
derived = {results / "routines.json": routines, results / "people.csv": people,
           current / "purchases.json": purchases, current / "field.json": field, results / "timing.json": timing, results / "interaction.json": visit, results / "audit.json": audit, results / "runs.csv": runs,
           results / "resources.csv": ("\n".join(csv_rows)+"\n").encode(),
           results / "evidence.json": json.dumps(cases, separators=(",", ":")).encode()}

editions = []
for n in range(27,33):
    folder=Path(f"results/m{n}")
    def content(key):
        path=folder/key
        return derived[path] if path in derived else path.read_bytes()
    stats=json.loads(content("routines.json"))["current"]
    agnes=next(r for r in csv.DictReader(content("people.csv").decode().splitlines()) if r["model"]=="current" and r["seed"]=="53" and r["id"]=="33")
    review=json.loads((folder/"review.json").read_text()) if n>27 else {}
    editions.append(dict(version=f"M{n}",metrics=stats["metrics"],agnes=agnes,**review))
crisis = run("cargo","run","--release","--locked","--example","crisis")
follow = run("cargo","run","--release","--locked","--example","follow")
if hashlib.sha256(crisis+follow).hexdigest() != (out / "crisis.sha256").read_text().strip():
    sys.exit("Review 1,000 matched crises and the four histories before updating crisis.sha256")
shock = run("cargo","run","--release","--locked","--example","famine")
if hashlib.sha256(shock).hexdigest() != (out / "famine.sha256").read_text().strip():
    sys.exit("Review the five food supplies and village 7 against docs/famine.md")
derived[results/"famine.csv"] = shock
paired = list(map(json.loads,crisis.splitlines()))
assert [k for k,_ in paired]==list(range(1000)) and all(len(row)==4 for _,row in paired)
derived[results/"crisis.jsonl"]=crisis
derived[results/"william.jsonl"]=follow
shortage=run("cargo","run","--release","--locked","--example","shortage")
dispute=run("cargo","run","--release","--locked","--example","dispute")
if hashlib.sha256(shortage+dispute).hexdigest() != (out / "shortage.sha256").read_text().strip():
    sys.exit("Review M39 shortage counts and the village 7 encounters")
derived[Path("results/m39/shortage.csv")]=shortage
derived[Path("results/m39/dispute.txt")]=dispute
justice=run("cargo","run","--release","--locked","--example","justice")
witnesses=run("cargo","run","--release","--locked","--example","justice","--","7")
if hashlib.sha256(justice+witnesses).hexdigest() != (out/"justice.sha256").read_text().strip():
    sys.exit("Review M40 paired villages and Matilda’s complaint")
derived[Path("results/m40/justice.csv")]=justice
derived[Path("results/m40/witnesses.txt")]=witnesses
society = run("cargo","run","--release","--locked","--example","society")
lean = run("cargo","run","--release","--locked","--example","lean_year")
if hashlib.sha256(society+lean).hexdigest() != (out/"society.sha256").read_text().strip():
    sys.exit("Review M50 village 44, cottage 8 in village 53 and the matched trials")
lines = society.decode().splitlines()
totals = [line for line in lines if not line.startswith(("HOME,","TRACE,"))]
homes = ["seed,cottage,min_health,open_loans,max_gap,high_turns,sleep,visits,work,shift_coin_gains,meals"]+[line[5:] for line in lines if line.startswith("HOME,")]
workshop = ["minute,actor,action,target"]+[line[6:].replace(" ,",",") for line in lines if line.startswith("TRACE,")]
assert len(homes)==1501 and len(totals)==213
for name, rows50 in [("society",totals),("households",homes),("workshop",workshop)]:
    derived[Path("results/m50")/(name+".csv")]=("\n".join(rows50)+"\n").encode()
derived[Path("results/m50/lean-year.csv")]=lean
subprocess.run(["cargo","build","--locked","--release","--example","community"],check=True)
focus=subprocess.run(["target/release/examples/community","10"],capture_output=True,check=True)
derived[current/"focus.csv"]=focus.stdout
derived[current/"events.csv"]=b"minute,actor,event,target\n"+focus.stderr
cohort=(current/"cohort.csv").read_bytes()
trial_rows = list(csv.DictReader(cohort.decode().splitlines()))
assert {(r["seed"],r["rules"],r["case"]) for r in trial_rows} == {
    (str(i),rules,case) for i in range(100) for rules in ("M50","M60")
    for case in ("blood","unmarked","ordinary")
}
for r in trial_rows:
    if r["rules"]=="M60" and r["case"]!="ordinary":
        removed,cleaned,buried,boards = (int(r[k]) for k in ("removed","cleaned","buried","boards"))
        assert not buried or 0 < removed <= buried
        if r["case"]=="blood":
            assert not boards or 0 < removed <= cleaned <= boards
        else:
            assert not cleaned
if len(cohort.splitlines())!=601 or not set(focus.stdout.splitlines())<=set(cohort.splitlines()):
    sys.exit("Review the M60 trial set and rerun examples/community with 100 seeds")


# Replay all four M60 failures and two controls. Compare the live traces
# with their rows in the archived population study.
subprocess.run(["cargo","build","--locked","--release","--example","delegation"],check=True)
sample = subprocess.run(["target/release/examples/delegation","0"],capture_output=True,check=True)
derived[latest/"encounters.csv"] = sample.stderr
full = (latest/"delegation.csv").read_bytes()
trials = list(csv.DictReader(full.decode().splitlines()))
assert len(trials)==600 and set(sample.stdout.splitlines()) <= set(full.splitlines())
baseline = {(r["seed"],r["case"]):r for r in trial_rows if r["rules"]=="M60"}
assert {(r["seed"],r["case"],r["rules"]) for r in trials} == {
    (*key, rule) for key in baseline for rule in ["M60","M61"]
}
for r in trials:
    assert int(r["asks"]) == int(r["accepted"]) + int(r["refusals"])
    if r["rules"]=="M60":
        prior = baseline[r["seed"],r["case"]]
        assert all(r[k]==prior[k] for k in ("removed","buried","boards","deaths"))
    if int(r["buried"]):
        assert 0 < int(r["removed"]) <= int(r["delivered"]) < int(r["buried"])
    if int(r["lay"]):
        assert int(r["lay"]) >= int(r["delivered"]) + 360
encounters = list(csv.DictReader(sample.stderr.decode().splitlines()))
trace = subprocess.run(["target/release/examples/delegation","100","--encounters"],capture_output=True,check=True)
assert len(trace.stdout.splitlines())==201 and set(trace.stdout.splitlines())<=set(full.splitlines())
assert set(sample.stderr.splitlines())<=set(trace.stderr.splitlines())
assert all(len(r.split(b","))==10 and r.isascii() for r in trace.stderr.splitlines())
derived[latest/"all-encounters.csv"]=trace.stderr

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

## Why did Peter keep waiting?

[Follow Peter and Hugh](https://zackharley.github.io/living-village/#continuity). Thirteen carpenters shared one plane in the old opening. The current game runs funded businesses from the first morning. [Read the decision review](../docs/continuity.md) and compare 22 runs.

## Can a carpenter learn to bake?

[Follow the workers](https://zackharley.github.io/living-village/#pathways) through 270 replays and inspect 100 village openings. [Read the market, scheduling and apprenticeship findings](../docs/pathways.md).

## Why did Peter’s household go hungry?

Three carpenters shared one household. None earned a business wage in the one-coin run. [Inspect all 60 replays](https://zackharley.github.io/living-village/#inquest) · [Read the findings and design decisions](../docs/inquest.md)

## How did Alan get through the next two months?

In Village 53, Alan earned 52 coins doing market jobs and finished day 60 alive. Five neighbours died. [Compare the four versions of each village](https://zackharley.github.io/living-village/#support) or [read the study](../docs/support.md).

## What happened to Thomas’s workshop?

[Follow the tenants](https://zackharley.github.io/living-village/#town) · [Study and limitations](../docs/town.md)

Edith rented the empty building and opened a bakery. Why did the business change hands five more times? Compare the daily staff lists, cash balances and earnings in ten villages.

## Why did the carpenters stop making boards?

[Compare the two businesses](https://zackharley.github.io/living-village/#firms) · [Read the audit and experiments](../docs/firms.md)

The carpenter can refuse a loss. Raising the price outside buyers pay brings work back, but changes how much wood reaches the bakery.

## Who gets the last load of firewood?

[Explore the bakery](https://zackharley.github.io/living-village/#orders) · [Read the study](../docs/orders.md)

Follow a week of paid lessons and compare the same ten villages as the bakery starts paying for inputs and hiring help.

## Can a smith learn to bake?

In village 7 Rose ruined her first batch. She tried again, produced seven loaves and kept her job as a smith. Compare survival when residents can return to former trades, practise alone or learn alongside experienced workers.

[Follow Rose and Hugh](https://zackharley.github.io/living-village/#skills) · [Design and controls](../docs/skills.md) · [320 replays](../results/m79/recovery.csv)

## Why did nobody bake?

In village 2 we kept the foresters working. By day 50 the bakery held all the fuel and flour it could store. The bread stall was empty. The last baker had already left the trade.

[Follow the people and replay nine conditions](https://zackharley.github.io/living-village/#collapse) · [Study and evidence](../docs/collapse.md)

## Can a family count on tomorrow’s wages?

Seven foresters in village 4 heard about better paying work. Within a little over four hours, all seven had changed trades. The bakery still had fuel, so the cost of losing those workers took days to reach the bread stall.

[Compare the decisions](https://zackharley.github.io/living-village/#bread) · [Methods and limits](../docs/bread.md) · [Bread accounts](../results/m70.8/bread.csv) · [Personal decisions](../results/m70.8/decisions.csv) · [116 alternatives](../results/m70.8/held.csv)

## What did Matilda do with five coins?

In village 53 Matilda left carpentry to learn two other trades. When she began with five extra coins, she commissioned a plane 41 minutes into the same morning and stayed a carpenter. Other residents also wanted timber, including the bakers.

[Explore M64–M70](https://zackharley.github.io/living-village/#production) · [Study and limits](../docs/productive.md) · [82 trials](../results/m70/production.csv) · [Matilda’s decisions](../results/m70/matilda.csv)

## Who pays when nobody buys boards?

In village 53 the workshop made 1,676 boards even when outside buyers refused every one. The shared treasury continued paying wages. Closing all trade drained that treasury.

[Compare three villages](https://zackharley.github.io/living-village/#trade) · [Method](../docs/boundary.md) · [Accounts](../results/m63/boundary.csv)

## Why did Matilda run out of money?

Matilda came to the workshop with 30 coins in savings. She and twelve other carpenters had one plane between them. By day 30 her savings were gone.

[Follow the money](https://zackharley.github.io/living-village/#earnings) · [Methods](../docs/earnings.md) · [Opening accounts](../results/m62/earnings.csv) · [One year later](../results/m62/wallets.csv)

## Who helped William when John refused?

John asked Margaret at the market. William found Peter. Margaret arrived first, and Peter found the workshop empty.

[Read the M61 study](../docs/delegation.md) · [Follow the encounters](https://zackharley.github.io/living-village/#society) · [600 trials](../results/m61/delegation.csv) · [Selected events](../results/m61/encounters.csv)

## Why did William leave in M60?

When Agnes entered the workshop, William recognized his housemate. He warned Agnes and headed home. Later that afternoon Alan carried Thomas to the chapel. Edith finished cleaning the workshop early on day three.

[Read the M60 study](../docs/community.md) · [Compare the village histories](https://zackharley.github.io/living-village/#society) · [600 trials](../results/m60/cohort.csv) · [Events](../results/m60/events.csv)

## Who took over the workshop in M50?

[Read the M50 study](../docs/society.md) · [Explore 1,500 households](https://zackharley.github.io/living-village/#society) · [All trials](../results/m50/society.csv) · [Workshop events](../results/m50/workshop.csv) · [Village 53](../results/m50/lean-year.csv)

## Who spoke up for William?

[Read the M40 study](../docs/justice.md) · [Compare villages](https://zackharley.github.io/living-village/#justice) · [All pairs](../results/m40/justice.csv) · [Village 7 encounters](../results/m40/witnesses.txt)

## Why did Thomas try to steal from William?

[Explore nine supplies and information conditions](https://zackharley.github.io/living-village/#shortage) · [Read the M39 study](../docs/shortage.md) · [All 900 runs](../results/m39/shortage.csv) · [Village 7](../results/m39/dispute.txt)

## M32 · Would William steal a loaf?

[Explore five food shortages and controls](https://zackharley.github.io/living-village/#famine) · [Read the findings](../docs/famine.md) · [Download the data](../{results}/famine.csv)

## {editions[-1]["title"]}

[Compare 1,000 villages](https://zackharley.github.io/living-village/#crisis) · [Four runs per seed](../{results}/crisis.jsonl) · [William’s turns](../{results}/william.jsonl)

{editions[-1]["review"]}

[Compare the milestones](https://zackharley.github.io/living-village/#needs)

{table(["Edition","Two days without eating","20 consecutive work delays","12 hours asleep per day"], [[v["version"], *[v["metrics"][k]["people"] for k in ("longest_fast","max_retries","sleep")]] for v in editions])}

## M27 baseline

[Explore the 200 villages](https://zackharley.github.io/living-village/#routines) · [Read the review](../docs/routines.md) · [Individual records](../{results}/people.csv) · [Examples](../{results}/routines.json) · [Purchases](../{current}/purchases.json)

All 229 villagers with a meal gap of at least two days were carpenters. In village 53, Agnes finally earned two coins but kept trying to work. Her stress prevented her from choosing a meal for hours even though she could afford bread.

## M26 · Walking to the bread stall

In village 48 we bought one of eight loaves at 10:02. Margaret had 489 coins the next morning, but the stall was empty. When we waited instead, Margaret bought the last loaf and ate. In village 7 the stall had 498 loaves. Buying one changed nobody’s routine in our day-long comparison.

[Current play guide](../docs/observer.md) · [Input replay](../{current}/field.json). Walk out of the workshop, turn toward the striped awning and buy bread. The studies below preserve the earlier village rules.

## Does speeding up the clock change the village?

[Compare four walks to market](https://zackharley.github.io/living-village/#clock) · [Results](../{results}/timing.json)

## Why could the player reach Thomas but not William?

[Follow a visit to the workshop](https://zackharley.github.io/living-village/#reach) · [Recorded actions](../{results}/interaction.json) · [Player guide](../docs/observer.md)

## Walk to market

[Mac release](https://github.com/zackharley/living-village/releases/tag/m21) · [Player controls](../docs/observer.md). Press W to leave the workshop. At the market press F3 to inspect the same village.

## Why did Hugh go hungry in a full market?

[Read the behaviour checks](https://zackharley.github.io/living-village/#audit) · [Hugh and Edith](../docs/audit.md) · [Recorded turns](../{results}/audit.json)

## Why did Peter miss dinner?

[Investigate the loan](https://zackharley.github.io/living-village/#investigate). Peter arrived with 220 coins and found no bread. Replaying that moment with one loaf let him eat. Removing the loaf from the other version left him hungry. Select any of the other villagers to check whether the same explanation fits.

{table(["Supply after the queue", "Different routines", "Tool buyers", "Bread buyers"], study)}

Each figure is an average across 100 pairs of villages. Buyers count once if they purchased in either version. [Study design and limitations](../docs/investigation.md) · [Resource comparisons](../{results}/resources.csv) · [Individual evidence](../{results}/evidence.json)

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

files = sorted({p for p in Path("results").glob("m*/*") if p.is_file()} | set(derived))
for p in files:
    report += f"- [{p.parent.name} · {p.name}](../{p})\n"
art = "<svg " + book.decode().split("<svg ",1)[1].split("</svg>",1)[0] + "</svg>"
accounts = list(csv.DictReader(Path("results/m62/earnings.csv").read_text().splitlines()))
wallets = list(csv.DictReader(Path("results/m62/wallets.csv").read_text().splitlines()))
assert len(accounts)==4900 and len(wallets)==60
for row in accounts:
    assert int(row["opening"]) == int(row["prestage"])
    assert int(row["opening"]) == sum(int(row[k]) for k in ("start","wages_after_debt","commission_received","market_pay","net_credit")) - sum(int(row[k]) for k in ("bread_cost","tool_cost","commission_paid"))
for arm, gap_totals in zip(("normal","within","equal"), ((1070,4805),(1014,4213),(0,14))):
    for day,total in zip(("90","365"),gap_totals):
        assert sum(int(r["gaps"]) for r in wallets if r["arm"]==arm and r["day"]==day)==total
trade_data = run("cargo","run","--locked","--release","--example","boundary")
assert trade_data == Path("results/m63/boundary.csv").read_bytes(), "Review M63 trade experiments"
trade_rows = list(csv.DictReader(trade_data.decode().splitlines()))
assert len(trade_rows)==3*7*5*12
subprocess.run(["cargo","build","--release","--locked","--example","productive"],check=True)
batch = subprocess.run(["target/release/examples/productive","--trace"],capture_output=True,check=True)
assert batch.stdout == Path("results/m70/production.csv").read_bytes()
assert batch.stderr == Path("results/m70/matilda.csv").read_bytes()
production = list(csv.DictReader(batch.stdout.decode().splitlines()))
assert len(production)==82*3
for program, file in [("bread","bread"),("working_days","decisions"),("continuations","held"),("household_pay","households-pay")]:
    evidence = run("cargo","run","--release","--locked","--example",program)
    assert evidence == Path(f"results/m70.8/{file}.csv").read_bytes(), f"Review {program}"
bread = list(csv.DictReader(Path("results/m70.8/bread.csv").read_text().splitlines()))
decisions = list(csv.DictReader(Path("results/m70.8/decisions.csv").read_text().splitlines()))
assert len([r for r in decisions if r["case"]=="undiscounted" and r["old"]=="forester" and r["action"]=="changed"])==7
trial = run("cargo","run","--release","--locked","--example","collapse")
assert trial == Path("results/m71/collapse.csv").read_bytes()
subprocess.run(["cargo","build","--release","--locked","--example","lessons"],check=True)
lesson_trace = subprocess.run(["target/release/examples/lessons","--scene"],capture_output=True,check=True)
assert lesson_trace.stdout == Path("results/m71/lessons.csv").read_bytes()
assert lesson_trace.stderr == Path("results/m71/scene.csv").read_bytes()
collapse = list(csv.DictReader(trial.decode().splitlines()))
assert len(collapse)==1080
skills_data = {}
for program in ("recovery","learn"):
    raw = run("cargo","run","--release","--locked","--example",program)
    assert raw == Path(f"results/m79/{program}.csv").read_bytes(), f"Review {program}"
    skills_data[program] = list(csv.DictReader(raw.decode().splitlines()))
assert len(skills_data["recovery"]) == 640
assert all(int(r["baked"]) == 0 for r in skills_data["recovery"] if r["supply"]=="0")
for r in skills_data["recovery"]:
    if r["mode"]=="baseline" and r["supply"] in ("5","20"):
        control = next(x for x in collapse if x["day"]==r["day"] and x["seed"]==r["seed"]
                       and x["case"]==("slow" if r["supply"]=="5" else "ordinary"))
        assert all(r[k]==control[k] for k in ("baked","alive","meals","wood","foresters","bakers"))
orders = {}
for program in ("orders","agreements"):
    raw = run("cargo","run","--release","--locked","--example",program)
    assert raw == Path(f"results/m86/{program}.csv").read_bytes(), f"Review {program}"
    orders[program] = list(csv.DictReader(raw.decode().splitlines()))
assert len(orders["orders"]) == 640
for r in orders["orders"]:
    if r["stage"] == "79":
        old = next(x for x in skills_data["recovery"] if x["seed"] == r["seed"]
                   and x["mode"] == "combined" and x["supply"] == r["supply"] and x["day"] == r["day"])
        assert all(old[k]==r[k] for k in ("alive","meals","baked","empty_hours","attempts","blocked","wood"))
firms = {}
for program, name in (("firm_audit","audit"),("firms","firms")):
    raw = run("cargo","run","--release","--locked","--example",program)
    assert raw == Path(f"results/m90/{name}.csv").read_bytes(), f"Review {program}"
    firms[name] = list(csv.DictReader(raw.decode().splitlines()))
assert len(firms["audit"]) == 1470 and len(firms["firms"]) == 340
for r in firms["firms"]:
    if r["case"] == "control":
        old = next(x for x in orders["orders"] if x["seed"] == r["seed"]
                   and x["stage"] == "85" and x["supply"] == "5" and x["day"] == r["day"])
        assert all(old[k] == r[k] for k in ("alive","meals","boards","till","sales","inputs","payroll"))
        assert old["baked"] == r["loaves"] and old["empty_hours"] == r["empty"]
        if r["day"] == "60":
            turns = [x for x in firms["audit"] if x["seed"] == r["seed"] and x["stage"] == "85"]
            assert sum(int(x["delays"]) for x in turns) == int(old["outbid"])
town = {}
for name, args in (("town",[]),("deaths",["--","--deaths"])):
    raw = run("cargo","run","--release","--locked","--example","town",*args)
    assert raw == Path(f"results/m105/{name}.csv").read_bytes(), f"Review {name}"
    town[name] = list(csv.DictReader(raw.decode().splitlines()))
assert len(town["town"]) == 2400
for r in town["town"]:
    if r["day"] == "60":
        assert 49-int(r["alive"]) == sum(d["seed"]==r["seed"] and d["case"]==r["case"] for d in town["deaths"])
    if r["case"]=="legacy" and r["day"] in ("30","60"):
        old = next(x for x in firms["firms"] if x["seed"]==r["seed"] and x["case"]=="ordinary" and x["day"]==r["day"])
        assert all(old[k]==r[k] for k in ("alive","meals","loaves","boards"))
raw = run("cargo","run","--release","--locked","--example","town","--","--linked")
assert raw == Path("results/m106/linked.csv").read_bytes(), "Review linked town"
linked = list(csv.DictReader(raw.decode().splitlines()))
assert len(linked)==len({(r["seed"],r["case"],r["rules"]) for r in linked})==120
for row in linked:
    assert 49-int(row["alive"]) == len(list(filter(None,row["dead"].split(" | "))))
    if row["rules"]=="0":
        control = next(t for t in town["town"] if t["seed"]==row["seed"] and t["case"]==row["case"] and t["day"]=="60")
        assert all(row[k]==control[k] for k in ("alive","loaves","boards","shifts","closed"))
raw = run("cargo","run","--release","--locked","--example","inquest")
assert raw == Path("results/m107/inquest.jsonl").read_bytes(), "Review M107 evidence"
inquest = list(map(json.loads,raw.splitlines()))
controls = {(int(r["seed"]),r["case"],int(r["rules"])):r for r in linked if r["rules"] in ("0","3")}
assert len(inquest)==len(controls)==60
for run107 in inquest:
    old = controls.pop((run107["seed"],run107["case"],run107["rules"]))
    people = run107["people"]
    assert len(people)==49 and len(run107["closures"])==int(old["closed"])
    assert " | ".join(p["name"] for p in people if p["trace"]["death"] is not None)==old["dead"]
    assert sum(p["previous_jobs"]+p["trace"]["labour"] for p in people)==int(old["labour"])
    assert sum(p["shifts"] for p in people)==int(old["shifts"])
    for f in run107["closures"]:
        assert f["opening"]+f["sales"]-f["bills"]-f["inputs"]-f["pay"]==f["cash"]
        assert f["sold"]+f["unsold"]==f["made"]
# Freeze observations for this historical edition only. Future policies may change outcomes.
current107 = [x for x in inquest if x["rules"]==3]
fatal = [p["trace"] for x in current107 for p in x["people"] if p["trace"]["death"] is not None]
assert len(fatal)==14 and all(t["fatal_damage"] and not t["carried"] for t in fatal)
assert sum(t["cash"]>=t["price"] for t in fatal)==2
assert sum(t["previous_action"]=="market labour" and t["death"]-t["last_job"]==60 for t in fatal)==2
bakers107 = [f for x in current107 for f in x["closures"] if f["trade"]=="Bakery"]
assert len(bakers107)==43 and all(0<f["due"]-f["cash"]<=min(f["unsold"],f["rival_sales"]) for f in bakers107)
raw = run("cargo","run","--release","--locked","--example","pathways")
assert raw == Path("results/m111/pathways.jsonl").read_bytes(), "Review M108–111"
pathways=list(map(json.loads,raw.splitlines()))
assert [v["seed"] for v in pathways]==list(range(100))
old_runs={(x["seed"],x["case"]):x for x in current107}
arms={"control","rotation","reserve","both","stagger","meal","lessons","unassisted","combined"}
assert sum(len(v["trials"]) for v in pathways)==270
for v in pathways:
    if not v["trials"]:
        continue
    assert {(r["case"],r["arm"]) for r in v["trials"]}=={(case,arm) for case in ["town","premium","shock"] for arm in arms}
    for r in v["trials"]:
        assert len(r["people"])==49 and len(r["instruction"])==sum(p[5] for p in r["people"])
        for day,i,j,site in r["instruction"]:
            assert 1<=day<=60 and i!=j and site in (1,9)
            assert all(r["people"][k-1][4]>0 for k in [i,j])
        if r["arm"]=="control":
            old=old_runs.pop((v["seed"],r["case"]))
            assert sum(r["closures"])==len(old["closures"])
            for p,q in zip(r["people"],old["people"]):
                assert p[0]==q["id"] and (p[1]==0)==(q["trace"]["death"] is not None)
                assert p[2:5]==[q["trace"]["labour"],q["trace"]["misses"],q["shifts"]]
assert not old_runs
raw = run("cargo","run","--release","--locked","--example","continuity")
assert raw == Path("results/m112/continuity.json").read_bytes(), "Review M112"
continuity = json.loads(raw)
assert len(continuity["runs"]) == 22
assert sum(row[1][0] for row in continuity["historical"]["workers"]) == 5219
payload = dict(continuity=continuity,pathways=pathways,inquest=inquest,linked=linked,town=town,firms=firms,orders=orders,skills=skills_data,collapse=collapse,bread=bread,decisions=decisions,production=production,trade=trade_rows,wallets=wallets,earnings=[r for r in accounts if r["trade"]=="carpenter"],delegation=trials,encounters=encounters,community=trial_rows,society=list(csv.DictReader(totals)),homes=list(csv.DictReader(homes)),justice=list(csv.DictReader(justice.decode().splitlines())),shortage=list(csv.DictReader(shortage.decode().splitlines())),famine=list(csv.DictReader(shock.decode().splitlines())),crisis=[v for _,v in paired],follow=list(map(json.loads,follow.splitlines())),editions=editions, latest=json.loads(routines), shopping=json.loads(purchases),
               routines=json.loads(Path("results/m27/routines.json").read_text()), purchases=json.loads(Path("results/m27/purchases.json").read_text()), field=json.loads(field), timing=json.loads(timing), visit=json.loads(visit), audit=json.loads(audit), cases=cases, study=study, art=art, data=data, summary=summary, story=story, version=version.upper(), rows=rows,
               book=base64.b64encode(book).decode(), docs={str(p):p.read_text() for p in docs},
               files={str(p):base64.b64encode(derived[p] if p in derived else p.read_bytes()).decode() for p in files})
html = (out / "template.html").read_text().replace("/*DATA*/",json.dumps(payload, ensure_ascii=False, separators=(",",":")).replace("<",r"\u003c"))
outputs = {
    Path("Village-Chronicle.html"): book,
    **derived,
    out / "README.md": report.encode(),
    Path("Observatory.html"): html.encode(),
}
for path, content in outputs.items():
    if "--check" in sys.argv:
        if not path.exists() or path.read_bytes() != content:
            sys.exit(f"Stale {path}. Run python3 observatory/build.py")
    else:
        path.write_bytes(content)
