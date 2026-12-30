"""Build the valley's static triangle batches. Python 3, NumPy. Metres, Y up."""
import math, random, struct, zlib
from pathlib import Path
from scipy.ndimage import gaussian_filter, map_coordinates
from functools import lru_cache
import numpy as np
from math import sin,cos,pi,hypot
random.seed(713)
R=random.uniform
pick=random.choice
tau=2*pi
out=bytearray()
tris=[]
colors=[]
def flush():
    a=np.asarray(tris,dtype='<f')
    n=np.cross(a[:,1]-a[:,0],a[:,2]-a[:,0])
    n/=np.maximum(.000001,np.linalg.norm(n,axis=1,keepdims=True))
    out.extend(struct.pack('<i',len(a)*3))
    out.extend(a[:,[0,2,1]].tobytes())
    out.extend(np.repeat(n,3,axis=0).tobytes())
    col=np.repeat(np.array(colors,dtype='<f')/255,3,axis=0)
    if len(a)>5000:
        corners=a[:,[0,2,1]].reshape(-1,3)
        contact=map_coordinates(shading,((corners+[24,1,24])*6).T,order=1,mode='constant')
        col*=np.maximum(.34,1-contact[:,None]*np.array([.97,.86,.76]))
    out.extend(col.tobytes())
    print(len(a),'faces')
    tris.clear();colors.clear()
@lru_cache(None)
def rgb(s):
    return tuple(bytes.fromhex(s))
def tint(c,t=1):
    return tuple(min(x*t,255) for x in (rgb(c) if isinstance(c,str) else c))
def tri(a,b,c,col):
    tris.append((a,b,c));colors.append(tint(col))
def quad(a,b,c,d,col):
    tri(a,b,c,col);tri(a,c,d,col)
def origin(x=0,z=0,angle=0,y=0):
    global ox,oz,co,si,oy
    ox,oz,co,si,oy=x,z,cos(angle),sin(angle),y
origin()
def P(x,y,z):
    return (ox+co*x+si*z,y+oy,oz-si*x+co*z)
def box(x,y,z,w,h,d,c):
    a,b,e,f=[P(x+i*w/2,y-h/2,z+j*d/2) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    A,B,E,F=[(u,v+h,t) for u,v,t in (a,b,e,f)]
    for face in [(a,A,B,b),(b,B,E,e),(f,e,E,F),(a,f,F,A),(A,F,E,B),(a,b,e,f)]:quad(*face,c)
def rod(a,b,r,col,n=6,end=None):
    x,y,z=a;dx,dy,dz=[b[i]-a[i] for i in range(3)]
    l=hypot(dx,dy,dz)
    if l<1e-5:return
    u,v,w=dx/l,dy/l,dz/l
    t=hypot(u,w)
    ax,az=(w/t,-u/t) if t>.0001 else (1,0)
    bx,by,bz=v*az,w*ax-u*az,-v*ax
    def ring(p,s):
        return [P(p[0]+s*(ax*cos(i*tau/n)+bx*sin(i*tau/n)),p[1]+s*by*sin(i*tau/n),p[2]+s*(az*cos(i*tau/n)+bz*sin(i*tau/n))) for i in range(n)]
    aa=ring(a,r);bb=ring(b,r if end==None else end)
    for i in range(n):
        quad(aa[i-1],aa[i],bb[i],bb[i-1],col)
    for i in range(2,n):
        tri(aa[0],aa[i],aa[i-1],col);tri(bb[0],bb[i-1],bb[i],col)
def stone(x,y,z,w,h,d,c,n=6):
    r=R(0,6)
    ring=[P(x+cos(r+i*tau/n)*w*R(.8,1.15),y+R(-.15,.23)*h,z+sin(r+i*tau/n)*d*R(.8,1.15)) for i in range(n)]
    crown=[P(x+cos(r+i*tau/n+.25)*w*.68,y+h*R(.6,.91),z+sin(r+i*tau/n+.25)*d*.68) for i in range(n)]
    for i in range(n):
        tri(ring[i-1],ring[i],P(x,y-h,z),c)
        quad(ring[i-1],crown[i-1],crown[i],ring[i],tint(c,R(.9,1.06)))
        tri(crown[i],crown[i-1],P(x,y+h,z),c)
def beam(a,b,w,c):
    rod(a,b,w,c,5)
timber='543625';trim='805032';oak='98633a';dark='39291f';rock=['80776a','938674','817b73','b2a08a','74685b']
def window(x,y,z):
    box(x,y,z,.92,1.15,.12,dark)
    box(x,y,z+.07,.75,.98,.06,pick(['f3b657','ed9b39','eebe74','334344']))
    for i in [-1,0,1]:box(x+i*.39,y,z+.115,.045,1,.05,timber)
    for i in [-1,0,1]:box(x,y+i*.48,z+.12,.83,.055,.05,timber)
    box(x,y-.58,z+.12,1.08,.09,.25,oak)
    for side in [-1,1]:
        for i in range(3):box(x+side*(.54+i*.12),y,z+.06,.108,1,.065,'48615a')
        for i in [-.33,.33]:box(x+side*.66,y+i,z+.1,.39,.06,.09,timber)
def flag(x,y,z,c):
    box(x,y,z,1.02,.07,.08,oak)
    for i in range(5):
        w=.72-.11*max(0,i-2)
        box(x,y-.18-i*.32,z,w,.33,.05,c)
    box(x,y-.55,z+.035,.09,.65,.035,'f4c881')
    box(x,y-.48,z+.035,.44,.09,.045,'f4c881')
def home(x,z,ang=0,w=5,h=3.5,d=5,hero=False,kind=''):
    houses.append((x,z,ang,w,d))
    origin(x,z,ang)
    plaster=pick(['dbc495','d4c6ad','c7ac83','dfc896'])
    roof=pick(['7a4330','955537','634032','465258','864c31'])
    if kind=='hall':roof='43515b'
    if kind=='shop':roof='98492c'
    box(0,h*.5,-d/2,w,h,d,plaster)
    box(0,.34,-d/2,w+.19,.73,d+.17,'76675b')
    a=w/2
    top=h+w*.54
    for j in (0,-d):
        tri(P(-a,h,j),P(a,h,j),P(0,top,j),plaster)
        for k in (-1,1):beam((0,top,j),(a*k,h,j),.15,dark)
        if hero:
            for k in range(-3,4):
                height=(top-h)*(1-abs(k)/4)
                box(k*a/4,h+height/2,j,.112,height,.19,timber)
    for side in (-1,1):
        for k in range(4):box(side*a,h*.5,-d*k/3,.19,h,.19,timber)
        for y in [.7,h-.08,h*.56] :box(side*a,y,-d/2,.2,.16,d+.12,timber)
        box(side*a*.37,h*.5,.02,.18,h,.21,timber)
        beam((side*a*.4,h-.22,.055),(side*(a-.07),.8,.055),.096,timber)
        if hero:
            for k in [1,2]:
                beam((side*a,1,-k*d/3),(side*a,h-.1,-(k-1)*d/3),.11,timber)
        # Overlapping broken rows of clay or slate tiles
        def tile(t,s):
            return P(side*t*(a+.45),top+.14-t*(top-h+.46),s)
        quad(tile(0,.51),tile(1,.51),tile(1,-d-.5),tile(0,-d-.5),tint(roof,.76))
        rows,cols=(int(w*2.3),int(d*3.3)) if hero else (5,5)
        for j in range(rows):
            for k in range(cols):
                t=j/rows;t2=(j+1)/rows+R(.003,.018)
                s=.51-k*(d+1.01)/cols
                s2=s-(d+1.01)/cols
                def up(tv,sv,dy):
                    a1,b1,c1=tile(tv,sv)
                    return (a1,b1+dy,c1)
                quad(up(t,s,.01),up(t,s2,.01),up(t2,s2,.075),up(t2,s,.075),tint(roof,R(.84,1.16)))
        beam((0,top+.13,.52),(side*(a+.5),h-.37,.52),.16,timber)
        beam((side*(a+.42),h-.35,.55),(side*(a+.42),h-.35,-d-.58),.15,dark)
    beam((0,top+.2,.57),(0,top+.2,-d-.56),.15,trim)
    for y in [.69,h-.05]:box(0,y,.05,w+.1,.19,.22,timber)
    box(0,1.21,.085,1.66,2.52,.19,dark)
    for j in range(7):box((j-3)*.19,1.10,.21,.175,2.22,.11,tint(oak,R(.7,1.08)))
    for y in [.36,1.81]:box(0,y,.28,1.36,.105,.045,dark)
    box(0,.06,.44,1.94,.18,.84,'95826d')
    if hero:
        rod((.42,1,.28),(.42,1,.4),.065,'d8a650')
        for side in [-1,1]:
            window(side*a*.67,1.79,.155)
            for i in range(8):
                stone(side*(.96+i*(a-.96)/8),.31,.12,.22,.36,.175,pick(rock))
            if h>4.5:window(side*a*.66,3.9,.14)
        window(0,h+.85,.17)
        for s in [-1,1]:
            box(s*.96,2.27,.38,.11,.12,.84,dark)
            box(s*.96,1.99,.74,.22,.34,.22,'ffb248')
            for y in [1.77,2.2]:box(s*.96,y,.74,.3,.095,.3,timber)
    box(a*.5,top-.85,-d*.69,.76,3.2,.73,'8a7060')
    box(a*.5,top+.77,-d*.69,.92,.21,.92,'634938')
    if hero:chimneys.append(P(a*.5,top+.9,-d*.69))
    if kind=='hall':
        for k in [-1,1]:flag(k*1.5,h-.26,.4,'922e24')
        box(0,top-1,-4,2.65,5,2.65,plaster)
        for k in [-1,1]:box(k*1.28,top-1,-2.7,.15,5,.15,dark)
        box(0,top+.72,-2.64,1,.99,.08,dark)
        rod((0,top+1.5,-4),(0,top+5.6,-4),2.46,'35454c',4,.04)
        rod((0,top+5.5,-4),(0,top+6.8,-4),.05,oak)
        tri(P(0,top+6.7,-4),P(0,top+5.8,-4),P(1.95,top+6.2,-4),'a63221')
    if kind=='shop':
        # Sawpit and open awning
        for xx in [-3.1,3.1]:
            box(xx,1.53,2.05,.19,3.1,.19,timber)
            beam((xx,2.22,2.05),(xx,3.25,.7),.085,trim)
        box(0,2.88,2.05,6.7,.19,.19,timber)
        for j in range(19):
            t=(j-9)*.36
            quad(P(t-.18,3.7,.12),P(t+.18,3.7,.12),P(t+.18,2.86,2.4),P(t-.18,2.86,2.4),tint(oak,R(.78,1)))
        for xx in [-2.6,-1.27]:
            for zz in [1.04,1.6]:box(xx,.43,zz,.11,.86,.11,timber)
        box(-1.92,.88,1.34,1.86,.15,.86,oak)
        for j in range(6):
            rod((1.1,.16+.31*(j//2),1+(j%2)*.45),(3.6,.16+.31*(j//2),1+(j%2)*.45),.17,timber,9)
            rod((1.09,.16+.31*(j//2),1+(j%2)*.45),(1.07,.16+.31*(j//2),1+(j%2)*.45),.135,'d8a467',9)
    origin()
chimneys=[]
houses=[]
home(-10,-1.8,.55,6.5,4.28,6,True,'shop')
skip=len(tris)*3
home(11,-1,-.76,5,3.7,5,True)
home(0,-10,0,8.4,5.7,7,True,'hall')
for a in [(-7,-9,.14),(7.7,-10,-.25),(-16,-6,.56),(16,-8,-.4),(-7,7,1.46),(7.8,8,-1.53),(-7,16,1.68),(7,17,-1.48)]:
    home(*a,5.25,R(3.6,5.3),5.7,True)
for j in range(14):home(-35+j*5.5,R(-26,-21),R(-.6,.6),4.6,R(3,6))
# Coopered barrels, wheel rims and a fenced lane
def barrel(x,z,s=1):
    for j in range(12):
        a=j*tau/12;b=(j+1)*tau/12
        c=tint(oak,R(.72,1.1))
        def edge(t,y,r):return P(x+s*cos(t)*r,s*y,z+s*sin(t)*r)
        for y,Y,r,r2 in [(0,.49,.31,.39),(.49,1,.39,.31)]:quad(edge(a,y,r),edge(a,Y,r2),edge(b,Y,r2),edge(b,y,r),c)
    for y,r in [(.15,.35),(.46,.402),(.81,.36),(1,.32)]:rod((x,y*s,z),(x,y*s+.046,z),r*s,'3f3932',12)
    rod((x,s,z),(x,s+.055,z),.289*s,oak,12)
for x,z in [(-6,-1.8),(-6.6,-2.35),(-5.85,-2.63),(-3.7,-8.3),(6.8,4.4),(7,-3),(7.7,-2.8),(3.8,7)]:
    barrel(x,z,R(.82,1.13))
for x,z in [(4,-4),(-4,6)]:
    for j in [-1,1]:
        for k in range(14):
            def rim(t):return (x+j*.87,.58+.55*cos(t),z+.55*sin(t))
            beam(rim(k*tau/14),rim((k+1)*tau/14),.073,dark)
            if k%2:beam(rim(k*tau/14),(x+j*.87,.58,z),.037,oak)
        box(x+j*.53,.57,z+1.8,.09,.1,3.35,timber)
        for k in range(3):box(x+j*.7,.8+k*.16,z,.09,.13,2.18,tint(oak,R(.8,1)))
    box(x,.68,z,1.56,.17,2.25,oak)
    barrel(x,z,.55)
for s in [-1,1]:
    for z0,n in [(3,8),(-8,3)]:
        for i in range(n):
            x=s*3.12;z=z0+i*1.8
            box(x,.46,z,.14,R(.99,1.22),.14,timber)
            if i:
                for y in [.32,.82]:box(x,y,z-.9,.09,.13,1.82,trim)
# colourful canvas booths
for x,z,ang in [(-4.45,-5.3,.42),(5.6,11,-1.6)]:
    origin(x,z,ang)
    for i in [-1,1]:
        for j in [0,1]:box(i*1.31,1.25,j,.09,2.5-j*.37,.09,timber)
    for j in range(10):
        a=-1.5+j*.3;c='a64228' if j%2 else 'eac792'
        quad(P(a,2.64,-.32),P(a+.3,2.64,-.32),P(a+.3,2.15,1.32),P(a,2.15,1.32),c)
        quad(P(a,2.15,1.32),P(a+.3,2.15,1.32),P(a+.3,1.93,1.32),P(a,1.93,1.32),c)
        tri(P(a,1.93,1.32),P(a+.3,1.93,1.32),P(a+.15,1.83,1.32),c)
    box(0,.47,.58,2.74,.92,.92,trim)
    for j in range(3):
        box(j*.9-.9,.96,.58,.84,.13,.89,oak)
        for k in range(19):stone(j*.9-1.22+R(0,.67),1.03,.32+R(0,.57),.11,.1,.11,['b3321c','e8aa32','a7b445'][j],4)
    origin()
# Soft contact shading field from the architecture.
volume=np.zeros((290,100,290),dtype=np.float32)
for a,b,c in tris:
    if max(abs(a[0]),abs(a[2]))>23:continue
    r=max(1,int(max(math.dist(a,b),math.dist(a,c),math.dist(b,c))*7))
    i,j=np.tril_indices(r+1)
    points=np.array(a)+(np.subtract(b,a)*j[:,None]+np.subtract(c,a)*(i-j)[:,None])/r
    x,y,z=np.clip(((points+[24,1,24])*6).astype(int),0,[289,99,289]).T
    volume[x,y,z]=1
shading=gaussian_filter(volume,2)*.66+gaussian_filter(volume,6)*1.45
flush()
def height(x,z):
    return -.04+min(1,max(0,(hypot(x,z)-18)*.07))*(1.4*sin(x*.22)+.85*cos(z*.29)+.092*(hypot(x,z)-15))
def gap(x,z):return min(abs(x)-2.15,abs(z)-1.31,hypot(x,z)-3.42)
def land(x,z):return P(x,height(x,z),z)
for x in range(-67,67):
    for z in range(-68,45):
        c='bfa17b' if gap(x+.5,z+.5)<R(-.5,.4) else pick(['838039','878341','8a883f','737b39'])
        quad(land(x,z),land(x,z+1),land(x+1,z+1),land(x+1,z),tint(c,R(.95,1.03)))
for j in range(2350):
    x=R(-13,13);z=R(-11,19)
    g=gap(x,z);s=R(.032,.14)
    if g<.46:stone(x,-.03,z,s,s*.32,s*.68,pick(['b29b7d','9e8467','957b62','ad9276','c6ac8b']),4)
for j in range(15000):
    x=R(-20,20);z=R(-18,22)
    if gap(x,z)<R(-.35,.25):continue
    y=height(x,z)-.018
    h=R(.085,.4)
    c=pick(['a8a64b','bcad59','697631','797d23','b89b3c','849441','c8b352'])
    for k in range(3):
        a=R(0,tau)
        tri(P(x-.04*cos(a),y,z-.04*sin(a)),P(x+.04*cos(a),y,z+.04*sin(a)),P(x+R(-.16,.16),y+h,z+R(-.15,.15)),c)
    if j%23==0:stone(x,y+h,z,.06,.051,.06,pick(['f5cf54','fbefe4','ca5729']),4)
flush()
def pine(x,z,h):
    y=height(x,z)
    rod((x,y-.6,z),(x,y+h*.87,z),.018*h,timber,5,.04)
    c=pick(['243e36','2c493c','365344','385340','466049'])
    for k in range(5):
        r=h*(.186-k*.021);v=y+h*(.16+k*.14)
        ring=[P(x+cos(t)*r*R(.84,1.15),v+R(-.06,.032)*h,z+sin(t)*r*R(.84,1.15)) for t in [j*tau/10+k for j in range(10)]]
        for j in range(10):
            tri(ring[j-1],P(x,v+h*(.35-k*.014),z),ring[j],tint(c,R(.84,1.15)*(1+k*.062)))
            tri(ring[j-1],ring[j],P(x,v-.032*h,z),tint(c,.65))
def oak_tree(x,z,h):
    y=height(x,z)
    rod((x,y-.4,z),(x+.2,y+h*.76,z),h*.045,timber,8,.13)
    c=pick(['c58621','bc5619','d9a435','a89220','8d963d'])
    for j in range(11):
        a=j*2.4;r=h*R(.14,.33);xx=x+cos(a)*r;zz=z+sin(a)*r;yy=y+h*(.52+j*.04)
        rod((x,y+h*.34,z),(xx,yy,zz),.12,timber,5,.05)
        for k in range(4):
            stone(xx+R(-.11,.11)*h,yy+R(0,.14)*h,zz+R(-.09,.09)*h,h*.17,h*.145,h*.17,tint(c,R(.76,1.19)),7)
for i in range(880):
    x,z=R(-59,59),R(-60,38)
    if hypot(x,z)>23 and not(abs(z+23)<6 and abs(x)<37):pine(x,z,R(5,16))
for x,z in [(-15,4),(15,4),(4.9,-7),(-4.9,3.85),(-5,-13),(5.8,12),(-18,-13),(16,-15),(-22,1),(18,7),(-6,18),(23,-11),(-10,-17),(11,-17)]:
    oak_tree(x,z,R(6,10))
flush()
# Granite ridge
for layer in range(2):
    rings=[]
    for j in range(7):
        row=[]
        for i in range(200):
            a=tau*i/200
            peak=18+12*abs(sin(a*4.5)) + 11*cos(a*11)+5*sin(a*19)+5*cos(a*31)+layer*8
            radius=58+layer*30+j*6+R(-3,3)
            row.append(P(cos(a)*radius,-4+peak*j/6+R(-2,2),sin(a)*radius))
        if j:
            for i in range(200):
                col='e0dacf' if row[i][1]>34+R(-3,3) else '666868'
                quad(rings[i-1],row[i-1],row[i],rings[i],tint(col,R(.85,1.14)))
        rings=row
flush()
from terrain_tiles import tiles
out=tiles(out,skip)
target=Path(__file__).resolve().parents[1]/'visual'
(target/'valley.bin').write_bytes(struct.pack('<i',len(out))+zlib.compress(out,4))
import json
(target/'hearths.json').write_text(json.dumps(chimneys))

from roads import bake
bake(target,houses,skip)
