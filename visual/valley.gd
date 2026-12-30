extends Node3D

var film: Dictionary
var camera := Camera3D.new()
var elapsed := 0.0
var caption: Label
var clock: Label
var place_label: Label
var notice: Label
var rendered := 0
var actors := []
var smoke := []
var running_native := false
var routes := []
var shots := []
func V(x,y,z):return Vector3(x,y,z)
const HERO = 2
const PERIOD = 33.0
const BASE = Vector3(0,0,0)
const SHOP = Vector3(-9.35,0,-0.79)
const LODGE = Vector3(10.35,0,-0.32)
const HALL = Vector3(0,0,-9.1)

func _ready():
    Engine.max_fps=60
    var args = OS.get_cmdline_user_args()
    for arg in args:
        if OS.has_feature("editor") and arg.begins_with("shots="): shots=arg.substr(6).split(",")
    var helper = OS.get_executable_path().get_base_dir().path_join("../Helpers/village").simplify_path()
    if not OS.has_feature("editor") and OS.has_feature("macos") and FileAccess.file_exists(helper):
        var lines=[]
        if OS.execute(helper,["film","7"],lines)==0 and lines.size()>0:
            var data=JSON.parse_string(lines[0])
            if data is Dictionary and data.has("frames") and data.frames.size()==76:
                film=data
                running_native=true
    if not running_native: film=JSON.parse_string(FileAccess.get_file_as_string("res://seed7.json"))
    lighting()
    terrain()
    actors_setup()
    atmosphere()
    add_child(camera)
    camera.near=.08
    camera.far=230
    hud()
    animate(0)

var terrain_material: ShaderMaterial
func terrain(skip=0):
    var f=FileAccess.open("res://valley.bin",FileAccess.READ)
    var size=f.get_32()
    var data=f.get_buffer(f.get_length()-4).decompress(size,FileAccess.COMPRESSION_DEFLATE)
    var mat=ShaderMaterial.new()
    terrain_material=mat
    mat.shader=preload("res://grain.gdshader")
    var noise=FastNoiseLite.new()
    noise.frequency=.028
    noise.fractal_octaves=5
    mat.set_shader_parameter("grain",ImageTexture.create_from_image(noise.get_seamless_image(256,256)))
    var cursor=0
    while cursor<size:
        var count=data.decode_u32(cursor)
        cursor+=4
        var arrays=[]
        arrays.resize(Mesh.ARRAY_MAX)
        arrays[Mesh.ARRAY_VERTEX]=bytes_to_var(PackedInt32Array([TYPE_PACKED_VECTOR3_ARRAY,count]).to_byte_array()+data.slice(cursor,cursor+12*count))
        cursor+=12*count
        arrays[Mesh.ARRAY_NORMAL]=bytes_to_var(PackedInt32Array([TYPE_PACKED_VECTOR3_ARRAY,count]).to_byte_array()+data.slice(cursor,cursor+12*count))
        cursor+=12*count
        var colors=PackedColorArray()
        colors.resize(count)
        for j in range(count):
            colors[j]=Color(data.decode_float(cursor),data.decode_float(cursor+4),data.decode_float(cursor+8))
            cursor+=12
        arrays[Mesh.ARRAY_COLOR]=colors
        if skip>0:
            for attr in [Mesh.ARRAY_VERTEX,Mesh.ARRAY_NORMAL,Mesh.ARRAY_COLOR]:
                arrays[attr]=arrays[attr].slice(skip)
            skip=0
            if arrays[Mesh.ARRAY_VERTEX].is_empty():continue
        var batch=MeshInstance3D.new()
        batch.mesh=ArrayMesh.new()
        batch.mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,arrays)
        batch.material_override=mat
        add_child(batch)

func lighting():
    var env=Environment.new()
    var sky=ProceduralSkyMaterial.new()
    sky.sky_top_color=Color("457a9c")
    sky.sky_horizon_color=Color("ffe8c2")
    sky.sky_curve=.21
    sky.sun_angle_max=18
    env.background_mode=Environment.BG_SKY
    env.sky=Sky.new()
    env.sky.sky_material=sky
    env.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
    env.ambient_light_color=Color("b4c5de")
    env.ambient_light_energy=.46
    env.fog_enabled=true
    env.fog_density=.009
    env.fog_light_color=Color("a7bbc5")
    env.fog_sun_scatter=.36
    env.tonemap_mode=Environment.TONE_MAPPER_LINEAR
    env.tonemap_exposure=.84
    get_world_3d().environment=env
    var sun=DirectionalLight3D.new()
    add_child(sun)
    sun.rotation_degrees=V(-34,55,0)
    sun.light_color=Color("ffdfa7")
    sun.light_energy=.93
    sun.shadow_enabled=true
    sun.directional_shadow_max_distance=64
    sun.shadow_bias=.034
    sun.shadow_normal_bias=1.1

const Walker=preload("res://actor.gd")
var last_t=-1.0
var fade: ColorRect
var evidence={}
func mark(site:int,i:int):
    var lane=((i%4)-1.5)*.42 if i!=2 else .0
    match site:
        0:
            if i==2: return V(0,0,.34)
            var seat=CAST.find(i)-1
            return V((-1 if seat%2 else 1)*(1.66+.78*(seat/2%2)),0,-1.45-1.18*floor(seat/4.0))
        1:return SHOP+V(lane,0,.2)
        16:return LODGE
        10:return HALL if i==HERO else HALL+V(1.55+lane,0,.45)
        2:return V(-6.85,0,-8.1)
        5:return V(6.94,0,7.8)
        6:return V(-6.4,0,7)
        8:return V(7.5,0,-8)
        9:return V(-1+lane,0,15)
        _:return V(lane,0,20)
const CAST=[2,3,5,6,7,9,10,13,15,16,17,21,27,28,29,31,33,38,43,45,46]
func actors_setup():
    for event in film.events:
        if event.actor==HERO:
            if event.has("response"):
                evidence.flight=event.at-film.start
            if event.kind=="report":
                if event.scores!=null:evidence.intent=event.at-film.start
                else:evidence.filed=event.at-film.start
    for i in CAST:
        var agent=Walker.new()
        add_child(agent)
        agent.dress(i)
        actors.append(agent)
        var route=[]
        var frames=film.frames
        var pose=frames[0][i]
        var depart=0
        route.append([0,mark(pose[0],i)])
        for m in range(1,frames.size()):
            var next=frames[m][i]
            if next[0]!=pose[0] or next[1]!=pose[1]:
                if pose[1]!=null and pose[0]!=0 and pose[1]!=0:
                    route.append([depart+film.roads[pose[0]],mark(0,i)])
                route.append([m,mark(next[0],i)])
                pose=next
                depart=m
        routes.append(route)
func sample(route,minute):
    for j in range(1,route.size()):
        if route[j][0]>=minute:
            var prev=route[j-1]
            return prev[1].lerp(route[j][1],float(minute-prev[0])/(route[j][0]-prev[0]))
    return route[-1][1]

func atmosphere(skip_shop=false):
    var stacks=JSON.parse_string(FileAccess.get_file_as_string("res://hearths.json"))
    if skip_shop:stacks.pop_front()
    for point in stacks:
        var plume=CPUParticles3D.new()
        add_child(plume)
        plume.position=V(point[0],point[1],point[2])
        plume.amount=10
        plume.lifetime=5.8
        plume.preprocess=5.8
        plume.direction=V(.3,1,.04)
        plume.initial_velocity_min=.65
        plume.initial_velocity_max=1.03
        plume.gravity=V(.16,0,.04)
        plume.spread=10
        plume.mesh=SphereMesh.new()
        plume.mesh.radial_segments=7
        plume.mesh.rings=3
        plume.scale_amount_min=.53
        plume.scale_amount_max=1.69
        plume.color_ramp=Gradient.new()
        plume.color_ramp.colors=PackedColorArray([Color(.86,.82,.76,.16),Color(.89,.87,.86,0)])
        var smat=StandardMaterial3D.new()
        smat.transparency=BaseMaterial3D.TRANSPARENCY_ALPHA
        smat.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
        smat.vertex_color_use_as_albedo=true
        plume.material_override=smat
        plume.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
    var leaves=CPUParticles3D.new()
    add_child(leaves)
    leaves.position=V(0,9,0)
    leaves.emission_shape=CPUParticles3D.EMISSION_SHAPE_BOX
    leaves.emission_box_extents=V(15,1,11)
    leaves.amount=196
    leaves.lifetime=12
    leaves.preprocess=12
    leaves.gravity=V(.08,-.15,0)
    leaves.initial_velocity_min=.13
    leaves.initial_velocity_max=.31
    leaves.angular_velocity_max=180
    leaves.mesh=QuadMesh.new()
    leaves.mesh.size=Vector2(.061,.084)
    var mat=StandardMaterial3D.new()
    mat.cull_mode=BaseMaterial3D.CULL_DISABLED
    mat.albedo_color=Color("edb654")
    leaves.material_override=mat

func hud():
    caption=Label.new()
    clock=Label.new()
    place_label=Label.new()
    notice=Label.new()
    fade=ColorRect.new()
    var layer=CanvasLayer.new()
    add_child(layer)
    var shade=TextureRect.new()
    layer.add_child(shade)
    shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
    var gradient=GradientTexture2D.new()
    gradient.fill_from=Vector2(.5,0)
    gradient.fill_to=Vector2(.5,1)
    gradient.gradient=Gradient.new()
    gradient.gradient.offsets=PackedFloat32Array([0,.21,.69,1])
    gradient.gradient.colors=PackedColorArray([Color(.04,.07,.09,.57),Color(0,0,0,0),Color(0,0,0,0),Color(.04,.056,.075,.87)])
    shade.texture=gradient
    var font=preload("res://book.ttf")
    for item in [notice,clock,place_label,caption]:
        layer.add_child(item)
        item.add_theme_color_override("font_color",Color("fff3da"))
        item.add_theme_color_override("font_shadow_color",Color(.04,.02,.01,.6))
        item.add_theme_constant_override("shadow_offset_y",2)
        item.add_theme_font_size_override("font_size",16)
    notice.text="T H E   L I V I N G   V I L L A G E"
    notice.position=Vector2(45,32)
    clock.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
    clock.offset_left=-416
    clock.offset_right=-45
    clock.offset_top=32
    clock.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
    place_label.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT)
    place_label.offset_left=45
    place_label.offset_top=-118
    place_label.add_theme_color_override("font_color",Color("ffcf83"))
    caption.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT)
    caption.offset_left=44
    caption.offset_top=-88
    caption.add_theme_font_override("font",font)
    caption.add_theme_font_size_override("font_size",34)
    layer.add_child(fade)
    fade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

func animate(t):
    var minute=clampf((t-5)*3,0,75)
    var dt=t-last_t
    last_t=t
    for i in range(actors.size()):
        if dt>.3: actors[i].last=sample(routes[i],maxf(0,minute-.15))
        actors[i].pose(sample(routes[i],minute),t,.05 if dt>.3 else dt)
    var p=actors[0].position
    var eye:Vector3
    var focus:Vector3
    var fov=47.
    var label=""
    var desc=""
    if t<5+evidence.flight/3.:
        eye=V(-.6+t*.2,4.6-t*.37,11.6-t*.93)
        focus=V(-1.5,2.7,-6)
        label="THE CARPENTER’S APPRENTICE"
        desc="A morning in the village"
    elif t<11:
        eye=p+V(4.3,2.5,2.5)
        focus=p+V(-.25,1.31,0)
        label="THE WORKSHOP"
        desc="William sees Thomas killed and flees."
    elif minute<evidence.intent:
        eye=p+V(-3.1,2.9,2.65)
        focus=p+V(.85,1.35,0)
        label="THE MARKET"
        desc="The apprentice in red runs home."
    elif t<23:
        eye=p+V(-3.1,2.9,2.65)
        focus=p+V(.38,1.32,0)
        label="WILLIAM’S COTTAGE"
        desc="Still in shock, William sets out to report the killing."
    elif minute<evidence.filed:
        eye=V(.8,2.6,p.z+4.16)
        focus=p+V(0,1.63,-.7)
        label="THE HALL"
        desc="William crosses the square."
    else:
        eye=V(-.7-(t-26)*.27,1.98+(t-26)*.78,-4.55+(t-26)*1.37)
        focus=V(0,1.35+(t-26)*.47,-9.68)
        label="THE HALL"
        desc="William names the player as the killer."
    camera.position=eye
    camera.look_at(focus)
    camera.fov=fov
    var stamp=int(film.start+minute)
    clock.text="SEED  %s      /      DAY  %d       %02d:%02d"%[str(int(film.seed)),stamp/1440,stamp/60%24,stamp%60]
    place_label.text=label
    caption.text=desc
    fade.color=Color(.035,.048,.057,maxf(1.-t/.8,(t-31.65)/1.35))
func _process(dt):
    if shots.size()>0:
        if rendered>=shots.size():
            get_tree().quit()
            return
        var at=float(shots[rendered])
        animate(at)
        rendered+=1
        await RenderingServer.frame_post_draw
        get_viewport().get_texture().get_image().save_png("/tmp/shot%d.png"%int(at))
    else:
        elapsed=fmod(elapsed+minf(.1,dt),PERIOD)
        animate(elapsed)
