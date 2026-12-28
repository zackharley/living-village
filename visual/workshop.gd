extends Node3D
# Low front walls expose the interior like a dollhouse. Their full footprints
# remain opaque in the simulation's line-of-sight test.
var gate=Node3D.new()
var materials={}
const OAK="744123"
const BEAM="492c20"
const PINE="bd854f"
func block(x,y,z,w,h,d,c,parent=self):
    var b=MeshInstance3D.new()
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
    # Carpenter's bench, plane, clamps and stacked stock.
    for x in [-9.25,-7.22]:
        for z in [-3.65,-3.12]:block(x,.52,z,.14,.96,.14,BEAM)
    block(-8.24,1,-3.38,2.43,.15,.84,PINE)
    for j in 3:block(-8.72,1.12+j*.07,-3.53,1.23,.064,.28,OAK)
    for j in 7:
        block(-11.63,.17+j*.145,-3.46,2.26-j*.06,.133,.68,PINE if j%2 else OAK)
    for x in [-12.45,-11.14]:
        block(x,.61,-3.45,.085,1.12,.72,BEAM)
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
