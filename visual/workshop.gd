extends Node3D
# Low front walls expose the interior like a dollhouse. Their full footprints
# remain opaque in the simulation's line-of-sight test.
var interiors={}
var furnishing=null
var variant=""
var gate=Node3D.new()
var materials={}
const OAK="744123"
const BEAM="492c20"
const PINE="bd854f"
func block(x,y,z,w,h,d,c,parent=self):
    var b=MeshInstance3D.new()
    if parent==self and furnishing!=null:parent=furnishing
    parent.add_child(b)
    b.mesh=BoxMesh.new()
    b.mesh.size=Vector3(w,h,d)
    b.position=Vector3(x,y,z)
    if not materials.has(c):
        var mat=StandardMaterial3D.new()
        mat.albedo_color=Color(c)
        materials[c]=mat
    b.material_override=materials[c]
    return b
func build(plan):
    for j in 19:
        block(-9.875,.025,-3.87+j*.263,6.28,.1,.255,["8a5838","966345","996745","865135"][j%4])
    for w in plan.walls:
        var x=(w[0]+w[2])/2.
        var z=(w[1]+w[3])/2.
        var dx=absf(w[0]-w[2])+.12
        var dz=absf(w[1]-w[3])+.12
        var h=2.95 if z==-4 or x==-13 else (.52 if z==1 else 2.12)
        block(x,h*.5,z,dx,h,dz,"c29873")
        for y in [.16,h]:
            block(x,y,z,dx+.085,.16,dz+.085,BEAM)
        for k in [0,2]:
            block(w[k],h*.5,w[k+1],.18,h+.26,.18,OAK)
    for x in [-12.25,-10.75,-8.95,-7.55]:
        block(x,1.6,-3.9,.14,2.85,.2,BEAM)
    for x in [-11.52,-8.24]:
        block(x,1.93,-3.82,1.23,1.36,.14,OAK)
        for i in [-1,1]:
            for j in [-1,1]:
                block(x+i*.265,1.93+j*.29,-3.72,.46,.52,.05,"ffbc59")
        for i in [-.69,.69]:
            block(x,1.93+i,-3.76,1.42,.1,.25,BEAM)
    # Independently batched interiors keep the footprint and door unchanged.
    for kind in ["workshop","vacant","converting","bakery"]:
        var group=Node3D.new()
        add_child(group)
        interiors[kind]=group
        furnishing=group
        if kind=="workshop":
            benches()
        elif kind=="vacant":
            for x in [-11.52,-8.24]:
                for y in [1.58,2.2]:
                    block(x,y,-3.61,1.6,.19,.08,OAK).rotation.z=.1
            block(-9.8,.18,-3.2,1.2,.2,.55,"796858")
        elif kind=="converting":
            for x in [-12.3,-10.6,-8.8,-7.1]:
                block(x,1.65,-3.1,.13,3.2,.13,PINE)
            for y in [1.25,2.65]:
                block(-9.7,y,-3.1,5.55,.14,.86,OAK)
            for j in 4:
                block(-10.2+j*.18,.25+j*.34,-3.35,1.75-j*.29,.33,.52,"b96438")
            for j in 5:
                block(-11.8,.17+j*.135,-3.32,1.6,.12,.83,PINE)
        else:
            bakehouse()
        preload("res://batch.gd").combine(group)
    furnishing=null
    display("workshop")
    var d=plan.door
    add_child(gate)
    gate.position=Vector3(d[0],0,d[1])
    var span=d[3]-d[1]
    for j in 9:
        block(0,1.07,(j+.5)*span/9.,.105,2.1,span/9.-.009,"884529" if j%2 else "a35530",gate)
    for y in [.36,1.72]:
        block(0,y,span*.5,.17,.11,span,"332c26",gate)
    block(0,1,span-.28,.27,.13,.12,"ffb94c",gate)
func set_shut(shut):
    gate.visible=shut

func make_plane():
    var tool=Node3D.new()
    add_child(tool)
    # Iron sole, beech stock, angled blade, rear tote and brass pin.
    block(0,.016,0,.16,.032,.52,"36383a",tool)
    block(0,.078,0,.155,.107,.51,"d48b39",tool)
    block(0,.17,.025,.123,.185,.032,"b0bab9",tool).rotation.x=-.56
    block(0,.15,.085,.11,.085,.072,"65351b",tool).rotation.x=-.56
    block(0,.183,-.16,.065,.161,.059,"66311c",tool).rotation.x=-.18
    block(0,.253,-.17,.08,.042,.115,"87451f",tool)
    block(0,.127,-.021,.169,.032,.044,"ffd47c",tool)
    block(0,.16,.192,.087,.06,.082,"66311c",tool)
    return tool

func display(kind):
    if variant==kind:return
    variant=kind
    for k in interiors:interiors[k].visible=k==kind

func bakehouse():
    block(-11.6,2.7,-3.55,.62,2.55,.62,"97452b")
    block(-11.6,4.04,-3.55,.79,.22,.78,BEAM)
    for j in 7:
        block(-11.6,.25+j*.29,-3.40,2.1-maxi(j-4,0)*.33,.29,1.03,"b75531" if j%2 else "d27442")
    block(-11.6,.98,-2.87,1.25,1.18,.08,"462324")
    for j in 6:
        block(-12.06+j*.18,.69,-2.81,.16,.31+(j*7%5)*.09,.09,"ffcc55" if j%2 else "fa742f")
    block(-11.6,.41,-2.78,1.6,.15,.34,"74412e")
    for i in 7:
        var angle=PI*i/6
        block(-11.6+.72*cos(angle),1.24+.53*sin(angle),-2.80,.27,.35,.2,"e9a464").rotation.z=angle
    for x in [-9.4,-7.3]:
        block(x,.87,-3.31,.11,1.66,.55,BEAM)
    for j in 3:
        block(-8.34,.40+.54*j,-3.3,2.47,.12,.65,PINE)
        for k in 4:
            var x=-9.12+k*.52
            var y=.58+.54*j
            block(x,y,-3.23,.44,.23,.45,"d98732")
            block(x,y+.14,-3.23,.34,.09,.37,"ffca68")
            block(x,y+.18,-3.23,.045,.05,.32,"ffefb4")
    for j in 7:
        block(-9.9+(j-3)*.78,3,-3.65,.78,.22,.8,"f1c884" if j%2 else "a14227")

func benches():
    # Carpenter's bench, plane, clamps and stacked stock.
    for x in [-9.25,-7.22]:
        for z in [-3.65,-3.12]:block(x,.52,z,.14,.96,.14,BEAM)
    block(-8.24,1,-3.38,2.43,.15,.84,PINE)
    for j in 3:block(-8.72,1.12+j*.07,-3.53,1.23,.064,.28,OAK)
    for j in 7:
        block(-11.63,.17+j*.145,-3.46,2.26-j*.06,.133,.68,PINE if j%2 else OAK)
    for x in [-12.45,-11.14]:
        block(x,.61,-3.45,.085,1.12,.72,BEAM)
