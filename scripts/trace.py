"""Read village dump JSON and walk recorded links in either direction."""
import json,sys
world=json.load(sys.stdin)
events={e["id"]:e for e in world["events"]}
children={}
for e in events.values():
    for parent in e["parents"]:
        children.setdefault(parent,[]).append(e["id"])
pending=[int(sys.argv[1])]
seen=set()
while pending:
    i=pending.pop()
    if i in seen:
        continue
    seen.add(i)
    e=events.get(i,{"id":i,"missing":True,"parents":[]})
    print(json.dumps(e))
    pending.extend(children.get(i,[]) if 'down' in sys.argv else e['parents'])
