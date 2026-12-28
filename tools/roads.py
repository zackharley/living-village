"""Bake walkable spokes from the valley generator's building footprints."""
from collections import deque
from math import sin,cos,hypot
import json

def bake(target,houses,skip):
    anchors=[(0,0),(-6,0),(-7,-8),(-7,22),(6,20),(6.4,8),(-5.6,7),
             (-19,5),(7,-8.5),(-5.8,16),(0,-9),(15,15),(-15,-4),(15,-6.5),(5.7,17)]
    cottages=[(x+sin(a)*1.5,z+cos(a)*1.5) for x,z,a,w,d in houses[11:]]
    cottages.insert(1,(10,-.25))
    anchors.extend(cottages)
    assert len(anchors)==30
    # Polylines are in metres. Each segment is also used to construct a wall.
    walls=[[-13,-4,-6.75,-4],[-13,-4,-13,1],[-13,1,-12.25,1],
           [-10.75,1,-6.75,1],[-6.75,-4,-6.75,-.85],
           [-9.75,-4,-9.75,-2.45],[-9.75,-.55,-9.75,1]]
    door=[-9.75,-2.45,-9.75,-.55]
    blocks=houses[1:]+[(-9.875,1,0,6.25,5),(-4.28,-4.3,.42,3,1.45),(5,11,-1.6,3,1.45)]
    for x,z in [(4,-4),(-4,6)]:
        blocks.append((x,z+3.55,0,2,4.85))
    for x in [-3.12,3.12]:
        blocks.extend([(x,15.65,0,.2,12.7),(x,-4.35,0,.2,3.7)])
    for x,z in [(-6,-1.8),(-6.6,-2.35),(-5.85,-2.63),(-3.7,-8.3),(6.8,4.4),(7,-3),(7.7,-2.8),(3.8,7),(-15,4),(15,4),(4.9,-7),(-4.9,3.85),(-5,-13),(5.8,12),(-18,-13),(16,-15),(-22,1),(18,7),(-6,18),(23,-11),(-10,-17),(11,-17)]:
        blocks.append((x,z+.5,0,1,1))
    def clear(i,j):
        for x,z,a,w,d in blocks:
            u,v=i/2-x,j/2-z
            if abs(u*cos(a)-v*sin(a))<w/2+.4 and -d-.4<u*sin(a)+v*cos(a)<.4:
                return False
        return True
    free={(i,j) for i in range(-80,81) for j in range(-55,51) if clear(i,j)}
    parent={(0,0):None}
    q=deque(parent)
    while q:
        x,z=q.popleft()
        for step in [(x+1,z),(x-1,z),(x,z-1),(x,z+1)]:
            if step in free and step not in parent:
                parent[step]=(x,z)
                q.append(step)
    def route(anchor):
        x,z=anchor
        pt=min(parent,key=lambda p:hypot(p[0]/2-x,p[1]/2-z))
        out=[]
        last=None
        while pt is not None:
            nxt=parent[pt]
            heading=(pt[0]-nxt[0],pt[1]-nxt[1]) if nxt else None
            if not out or heading!=last:out.append([pt[0]/2,pt[1]/2])
            pt,last=nxt,heading
        return out
    roads=list(map(route,anchors))
    assert roads[1]==[[-6,0],[0,0]]
    assert len(set(tuple(r[0]) for r in roads))==30
    data=dict(blocks=blocks[:len(houses)-1]+blocks[len(houses):],walls=walls,door=door,roads=roads,skip=skip)
    (target/'streets.json').write_text(json.dumps(data,indent=1)+'\n')
