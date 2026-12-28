extends Node3D
var legs=[]
var shins=[]
var arms=[]
var waist=Node3D.new()
var chest=Node3D.new()
var neck=Node3D.new()
var hero=false
var phase=0.0
var last:Vector3
var face=0.0
static var fabrics={}
func joint(parent,p):
    var j=Node3D.new()
    parent.add_child(j)
    j.position=p
    return j
func form(parent,x,y,z,r1,r2,h,c,depth=1.0):
    var mesh=MeshInstance3D.new()
    var shape=CylinderMesh.new()
    shape.top_radius=r2
    shape.bottom_radius=r1
    shape.height=h
    shape.radial_segments=9
    shape.rings=0
    mesh.mesh=shape
    if !fabrics.has(c):
        var mat=StandardMaterial3D.new()
        mat.albedo_color=Color(c)
        mat.roughness=.93
        fabrics[c]=mat
    mesh.material_override=fabrics[c]
    mesh.scale.z=depth
    mesh.position=Vector3(x,y,z)
    parent.add_child(mesh)
    return mesh
func dress(i:int):
    hero=i==2
    var skin=["c88c62","a86847","db9f70","ae7352"][i%4]
    var coat="ba3520" if hero else ["456467","805234","806040","6a7751","755045","5c6669","ac7744"][i%7]
    var hood="912513" if hero else ["4e4231","4e614e","663f35","286566","80553e"][i%5]
    if i==0:
        coat="275193"
        hood="efaa32"
    var leather="442f26"
    var wool="d6bc8d"
    var hair=["563b23","38291e","804621","403126"][i%4]
    var h=1.0 if hero else .91+.026*(i%6)
    scale=Vector3(h,h,h)
    add_child(waist)
    waist.position.y=.88
    waist.add_child(chest)
    chest.add_child(neck)
    neck.position.y=.56
    form(chest,0,.28,0,.195,.255,.48,coat,.67)
    form(chest,0,.06,0,.221,.22,.09,leather,.8)
    form(chest,0,.06,.174,.033,.033,.018,"d8a354").rotation.x=PI/2
    form(chest,.2,.01,.06,.066,.082,.156,"69412c",1.24)
    form(waist,0,-.076,0,.262,.2,.245,coat,.82)
    if !hero and i%4==1:
        form(waist,0,-.315,0,.34,.21,.68,coat,.92)
    form(chest,0,.49,0,.308,.16,.176,hood,.76)
    form(chest,0,.485,.192,.035,.035,.018,"e6ba67").rotation.x=PI/2
    form(neck,0,.128,.022,.108,.144,.247,skin,1.06)
    form(neck,0,.219,0,.156,.141,.142,hair,1.1)
    form(neck,0,.106,-.053,.122,.147,.168,hair,.91)
    form(neck,0,.105,.167,.028,.012,.065,skin)
    for side in [-1,1]:
        form(neck,.054*side,.145,.15,.012,.012,.019,"463323")
        form(neck,.13*side,.12,.008,.024,.023,.063,skin)
    if hero or i%2==0:
        form(neck,0,.26,-.02,.17,.151,.11,hood,1.09)
        form(neck,0,.34,-.043,.15,.07,.08,hood,1.12)
        form(neck,0,.235,-.013,.173,.172,.041,coat,1.07)
    else:
        form(neck,0,.267,0,.239,.227,.028,"987043")
        form(neck,0,.316,0,.153,.114,.106,"ae854f")
    for side in [-1,1]:
        var hip=joint(waist,Vector3(side*.115,0,0))
        legs.append(hip)
        form(hip,0,-.207,0,.075,.1,.43,"544637")
        var knee=joint(hip,Vector3(0,-.4,0))
        shins.append(knee)
        form(knee,0,-.202,0,.058,.083,.398,leather)
        form(knee,0,-.09,0,.085,.09,.08,"60412c")
        form(knee,0,-.408,.048,.084,.07,.118,leather,1.74)
        var shoulder=joint(chest,Vector3(side*.246,.42,0))
        arms.append(shoulder)
        shoulder.rotation.z=side*.1
        form(shoulder,0,-.134,0,.068,.092,.298,coat)
        var elbow=joint(shoulder,Vector3(0,-.271,0))
        form(elbow,0,-.114,0,.052,.072,.243,wool)
        form(elbow,0,-.216,0,.056,.064,.105,leather)
        form(elbow,0,-.31,0,.049,.056,.112,skin)
    face=i*2.38
    phase=i
func pose(p:Vector3,t:float,dt:float):
    var speed=0.0
    if dt>0 and dt<.3:
        var delta_pos=p-last
        speed=delta_pos.length()/dt
        if speed>.02:face=atan2(delta_pos.x,delta_pos.z)
        phase+=minf(3.0,speed)*dt*4.45
    position=p
    last=p
    rotation.y=face
    var stride=clampf(speed*.49,0,1)
    waist.position.y=.874+.035*abs(sin(phase))*stride+.006*sin(t*2+face)
    chest.rotation.x=.19*stride if hero else .06*stride
    chest.rotation.y=sin(phase)*stride*.11
    neck.rotation.y=.2*sin(t*1.8+face)
    for j in range(2):
        var cycle=phase+j*PI
        legs[j].rotation.x=-cos(cycle)*stride*.59
        shins[j].rotation.x=maxf(0,-sin(cycle))*stride*.83
        arms[j].rotation.x=cos(cycle)*stride*.57+.03*sin(t+face)
        arms[j].get_child(1).rotation.x=-.21-stride*.88
