import json,sys,statistics as st
groups={}
for line in sys.stdin:
    r=json.loads(line)
    groups.setdefault(r['case'],[]).append(r)
for case,rows in groups.items():
    assert [x['seed'] for x in rows]==[x['seed'] for x in groups['alive']]
    out={key:sum(bool(r[key]) for r in rows) for key in ['reports','named_player','other_suspect','settled','apprentice_report']}
    out.update(case=case,count=len(rows),mean_informed=st.mean(r['informed'] for r in rows),max_streak=max(r['longest_run'] for r in rows),mean_board_delta=st.mean(r['boards']-a['boards'] for r,a in zip(rows,groups['alive'])),mean_family_delta=st.mean(r['household_coins'][0]-a['household_coins'][0] for r,a in zip(rows,groups['alive'])))
    for label,high in [('low',False),('high',True)]:
        s=[r for r in rows if (r['apprentice_courage']>=50)==high]
        out[label]=[sum(r['apprentice_report'] for r in s),len(s)]
    print(json.dumps(out))
