"""Summarize the eight paired branches from village study JSON lines."""
import collections, json, statistics, sys
groups=collections.defaultdict(dict)
for row in map(json.loads,sys.stdin):
    group=groups[row['case']]
    assert row['seed'] not in group
    group[row['seed']]=row
assert len(groups)==8
for case,group in groups.items():
    assert group.keys()==groups['control'].keys()
    filings=[r['report_minute'] for r in group.values() if r['report_minute'] is not None]
    choices=collections.Counter((r['response'] or {}).get('choice','none') for r in group.values())
    print(json.dumps(dict(case=case,n=len(group),responses=choices,
        first_hour=sum(t<=60 for t in filings),filed=len(filings),
        median_if_filed=statistics.median(filings) if filings else None,
        work_at_one_minute=sum(r['william'][0]['activity']=='work' for r in group.values()),
        named_in_week=sum(r['william'][3]['player_named'] for r in group.values()),
        boards_delta_month=statistics.mean(r['william'][-1]['boards']-groups['control'][i]['william'][-1]['boards'] for i,r in group.items()))))
