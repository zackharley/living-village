extends "res://valley.gd"
const Pipe=preload("res://pulse.gd")
const GOLD=Color("f6c27e")
const IVORY=Color("fff0d5")
const DIM=Color("a6bcb6")
var shop=preload("res://workshop.gd").new()
var child={}
var world={}
var pipe=Pipe.new()
var agents=[]
var scene_time=0.
var distance=6.6
var tilt=.67
var yaw=.12
var ttl=0.
var residue=0.
var credit=0
var axis=Vector2.ZERO
var running=false
var sun_light
var tool
var location
var purse
var prompt
var feedback
var menu_box
var choices
var pause_box
var inspector
var roster
var info
var diary
var heading
var note
var history
var new_game
func position_tool():
    var loc=world.plane
    tool.rotation=Vector3.ZERO
    match loc.kind:
        "Bench":
            tool.position=V(-7.61,1.081,-3.35)
            tool.rotation.y=1.28
        "Floor":
            tool.position=ground(Vector2(world.floor[0],world.floor[1]))+V(0,.04,0)
            tool.rotation.y=.76
        _:
            var a=agents[loc.actor]
            if loc.kind=="Using":
                var stroke=sin(scene_time*4.)
                a.rotation.y=PI
                a.chest.rotation.x=.19+.09*stroke
                for j in 2:
                    a.arms[j].rotation.x=-.62-stroke*.19
                    a.arms[j].rotation.z=.32 if j==0 else -.32
                    a.elbows[j].rotation.x=-.72
                tool.global_transform=a.global_transform*Transform3D(Basis.IDENTITY,V(0,.91,.55+.095*stroke))
            else:
                var elbow=a.elbows[1]
                tool.global_transform=elbow.global_transform*Transform3D(Basis.IDENTITY,V(0,-.49,.15))

var quality=false
func update_quality():
    # Keep UI text at the display resolution even on Retina screens.
    var viewport=get_viewport()
    var height=get_window().size.y
    viewport.scaling_3d_scale=1.0 if quality else clampf(900.0/maxf(1,height),.25,1.)
    viewport.msaa_3d=Viewport.MSAA_2X if quality else Viewport.MSAA_DISABLED
    sun_light.directional_shadow_mode=DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS if quality else DirectionalLight3D.SHADOW_ORTHOGONAL
    sun_light.directional_shadow_max_distance=64 if quality else 30

func _ready():
    Engine.max_fps=60

    lighting()
    sun_light=get_child(0)
    var plan=JSON.parse_string(FileAccess.get_file_as_string("res://streets.json"))
    terrain(int(plan.skip))
    add_child(shop)
    shop.build(plan)
    preload("res://batch.gd").combine(shop)
    preload("res://batch.gd").combine(shop.gate)
    tool=shop.make_plane()
    preload("res://batch.gd").combine(tool)
    get_viewport().size_changed.connect(update_quality)
    update_quality()
    # Warm light under the eaves keeps faces readable in the workshop shade.
    var lamp=OmniLight3D.new()
    add_child(lamp)
    lamp.position=SHOP+V(1.2,2.5,2.2)
    lamp.light_color=Color("ffcd92")
    lamp.light_energy=3.4
    lamp.omni_range=5.8
    atmosphere(true)
    add_child(camera)
    camera.near=.07
    camera.far=250
    camera.fov=49
    for i in 50:
        var npc=Walker.new()
        add_child(npc)
        npc.dress(i)
        agents.append(npc)
    controls()
    var args=OS.get_cmdline_user_args()
    var seed="7"
    var setup="village"
    for arg in args:
        if arg.begins_with("seed="):seed=arg.substr(5)
        if arg.begins_with("scenario="):setup=arg.substr(9)
    start_village(seed,setup)

func start_village(seed,setup):
    drain()
    pause_box.hide()
    diary.hide()
    inspector.hide()
    new_game.hide()
    roster.clear()
    ttl=0
    feedback.hide()
    yaw=.12
    tilt=.67
    distance=6.6
    residue=0
    scene_time=0
    if child.has("stdio"):
        exchange([0,0,0,false,setup if setup in ["wages","fuel","productive","village","aftermath","winter","public","hidden","false","quiet","few","none"] else "restart-witness" if setup=="audit-witness" else "restart",int(seed)])
        draw_field(0)
        return
    var path=OS.get_executable_path().get_base_dir().path_join("../Helpers/village").simplify_path()
    if OS.has_feature("editor"):
        path=ProjectSettings.globalize_path("res://../target/release/village").simplify_path()
    if FileAccess.file_exists(path):child=OS.execute_with_pipe(path,["field",seed,setup])
    if not child.has("stdio"):
        offline()
        return
    exchange([0,0,0,false,"",0])
    draw_field(0)

func controls():
    var layer=CanvasLayer.new()
    add_child(layer)
    var plaque=panel(layer,22,20,270,84)
    location=label(plaque,"",16,6,238,36,25,IVORY,true)
    purse=label(plaque,"",16,43,248,26,14,GOLD)
    var keys=panel(layer,282,654,716,47)
    label(keys,"WASD Walk    Shift Run    Drag Look    E Nearby    J Journal    Esc Pause    F3 Inspect    F4 Quality",12,5,692,36,14,DIM).horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    prompt=button(layer,"",478,594,324,toggle_actions)
    feedback=label(layer,"",240,527,800,54,16,IVORY)
    feedback.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
    feedback.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    feedback.add_theme_stylebox_override("normal",style("112324ed","ad925c"))
    feedback.visible=false
    menu_box=panel(layer,22,120,340,166)
    label(menu_box,"Within reach",14,9,250,34,22,IVORY,true)
    choices=menu(menu_box,[],14,53,310)
    button(menu_box,"Cancel",14,108,110,toggle_actions)
    var confirm=button(menu_box,"Confirm   ·   Enter",134,108,190,commit)
    highlight(confirm,true)
    menu_box.hide()
    pause_box=button(layer,"Paused    ·    Resume",514,128,252,toggle_pause)
    pause_box.hide()
    new_game=panel(layer,416,172,448,536)
    label(new_game,"Restart  ·  F5 save  ·  F9 load",18,5,408,38,18,IVORY,true)
    button(new_game,"Village 7   ·   Plenty",16,53,200,func():start_village("7","control"))
    button(new_game,"Village 48   ·   Market",232,53,200,func():start_village("48","control"))
    button(new_game,"Village 44   ·   Calm",16,96,200,func():start_village("44","control"))
    button(new_game,"44   ·   After the killing",232,96,200,func():start_village("44","audit-witness"))
    button(new_game,"7   ·   Public handout",16,139,200,func():start_village("7","public"))
    button(new_game,"7   ·   Concealed",232,139,200,func():start_village("7","hidden"))
    button(new_game,"7   ·   False rumour",16,182,200,func():start_village("7","false"))
    button(new_game,"7   ·   Five witnesses",232,182,200,func():start_village("7","few"))
    button(new_game,"7   ·   Quiet handout",16,225,200,func():start_village("7","quiet"))
    button(new_game,"7   ·   No food",232,225,200,func():start_village("7","none"))
    button(new_game,"7   ·   Living village",16,268,200,func():start_village("7","village"))
    button(new_game,"44   ·   Aftermath",232,268,200,func():start_village("44","aftermath"))
    button(new_game,"7   ·   Failed harvest",16,310,200,func():start_village("7","winter"))
    button(new_game,"53   ·   Matilda",232,310,200,func():start_village("53","village"))
    button(new_game,"53   ·   Bread wages",16,478,200,func():start_village("53","wages"))
    button(new_game,"7   ·   Scarce fuel",232,478,200,func():start_village("7","fuel"))
    button(new_game,"53   ·   New trades",16,436,200,func():start_village("53","productive"))
    button(new_game,"9   ·   New trades",232,436,200,func():start_village("9","productive"))
    button(new_game,"34   ·   Recruit help",16,352,200,func():start_village("34","aftermath"))
    button(new_game,"68   ·   Two helpers",232,352,200,func():start_village("68","aftermath"))
    button(new_game,"25   ·   No priest",16,394,200,func():start_village("25","aftermath"))
    button(new_game,"75   ·   No priest",232,394,200,func():start_village("75","aftermath"))
    new_game.hide()
    diary=panel(layer,22,120,670,510)
    heading=label(diary,"",20,12,600,36,24,GOLD,true)
    note=label(diary,"",20,54,635,50,15,DIM)
    history=put(diary,RichTextLabel.new(),20,119,631,370)
    history.add_theme_font_size_override("normal_font_size",16)
    history.add_theme_color_override("default_color",IVORY)
    diary.hide()
    inspector=panel(layer,862,18,398,615)
    label(inspector,"M70.9    /    Observer",15,10,320,34,22,GOLD,true)
    roster=menu(inspector,[],15,54,364)
    roster.item_selected.connect(func(_i):details())
    info=put(inspector,RichTextLabel.new(),17,104,360,490)
    info.add_theme_font_size_override("normal_font_size",15)
    inspector.hide()

func details():
    if not inspector.visible or not world.has("journal"):return
    var c=world.cast[roster.selected]
    var lines="%s   ·   %s\nPosition   %.1f, %.1f    ·    Health   %d\nSeed %s   ·   %d fps\n"%[c[5],c[3],c[1],c[2],c[4],world.seed,Engine.get_frames_per_second()]
    if c[7]!=null and c[7].need!="":
        var m=c[7]
        lines+="\nHunger %d   ·   Fatigue %d\nLast decision   %s\n%s   ·   %s\nGoal   %s\nPlan   %s\nWhy   %s\nReview   %s\n"%[c[8],c[9],stamp(m.at),m.need,m.urgency,m.goal,m.strategy,m.reason,m.review]
    if c[7]!=null and c[7].previous!="":lines+="Last work change   "+c[7].previous+"\n"
    if c[7]!=null and c[7].budget>0:lines+="Meal estimate   "+stamp(c[7].meal_due)+"\nBudget   %d coins   ·   Packed %d loaves\n"%[c[7].budget,c[7].stored]
    if c[7]!=null and c[7].social!="":lines+="Last food encounter   "+c[7].social+"\n"
    if c.size()>10:lines+="\n"+c[10]+"\n"
    lines+="\nRecent events (last 10)\n"
    for event in world.events:
        lines+="\n%02d:%02d   %s   ·   %s"%[int(event.at/60)%24,int(event.at)%60,world.cast[event.actor][0],event.kind]
    info.text=lines

func toggle_pause():
    if menu_box.visible:menu_box.hide()
    elif diary.visible:
        diary.hide()
        inspector.hide()
    else:
        pause_box.visible=not pause_box.visible
        new_game.visible=pause_box.visible

func toggle_actions():
    if menu_box.visible:
        menu_box.hide()
        return
    if pause_box.visible or diary.visible or world.is_empty():return
    drain()
    if world.actions.is_empty():
        show_message("Move closer to a villager, the workshop door or a stall.")
        return
    choices.clear()
    for item in world.actions:choices.add_item(item[2])
    menu_box.show()

func commit():
    if not menu_box.visible:return
    var item=world.actions[choices.selected]
    menu_box.hide()
    send([0,0,0,false,item[0],int(item[1])])

func show_message(text):
    feedback.text=text
    feedback.show()
    ttl=7

func offline():
    child={}
    show_message("Simulation unavailable. Keep the app bundle intact.")

func accept(reply):
    if not reply is Dictionary:
        offline()
        return
    world=reply
    if roster.item_count==0:
        for c in world.cast:roster.add_item(c[0])
    var sec=int(world.seconds)
    location.text=world.place
    purse.text="%02d:%02d:%02d    ·    %d coins    ·    %d loaves"%[sec/3600%24,sec/60%60,sec%60,world.coins,world.bread]
    prompt.visible=world.actions.size()>0
    if prompt.visible:prompt.text="E    ·    "+world.actions[0][2]+("    +" if world.actions.size()>1 else "")
    if world.message!="":show_message(world.message)
    shop.set_shut(world.closed)
    details()

func exchange(input):
    accept(Pipe.exchange(child.stdio,JSON.stringify(input)))

func send(input):
    if not pipe.submit(child.stdio,JSON.stringify(input)):offline()

func drain():
    if pipe.receive(true):accept(pipe.result)
    if credit>0 and child.has("stdio"):
        exchange([credit,axis.x,axis.y,running,"",0])
        credit=0

func _exit_tree():
    pipe.shutdown()
    if child.has("stdio"):child.stdio.close()

func _process(dt):
    if pipe.receive(false):accept(pipe.result)
    if world.is_empty() or not child.has("stdio"):return
    var paused=pause_box.visible or diary.visible or menu_box.visible
    if not paused:
        scene_time+=dt
        ttl-=dt
        feedback.visible=ttl>0
        residue+=dt*60.
        var n=floori(residue)
        residue-=n
        axis=Vector2(int(Input.is_key_pressed(KEY_D))-int(Input.is_key_pressed(KEY_A)),int(Input.is_key_pressed(KEY_S))-int(Input.is_key_pressed(KEY_W))).rotated(-yaw)
        running=Input.is_key_pressed(KEY_SHIFT)
        credit+=n
        if not pipe.pending and credit>0:
            var steps=mini(credit,3600)
            send([steps,axis.x,axis.y,running,"motion",0])
            credit-=steps
    draw_field(0 if paused else dt)

func draw_field(dt):
    if world.is_empty():return
    for i in agents.size():
        var a=agents[i]
        var c=world.cast[i]
        var pos=ground(Vector2(c[1],c[2]))
        a.pose(pos,scene_time,dt if a.last.distance_to(pos)<.85 else 0)
        a.perform(c[3] if i and c[4]>0 else "",c[5],scene_time,i)
        a.rotation.z=PI/2 if c[4]<=0 else 0
    position_tool()
    feedback.visible=ttl>0 and not diary.visible and not pause_box.visible
    prompt.visible=not world.actions.is_empty() and not diary.visible and not pause_box.visible and not menu_box.visible
    var center=agents[0].position+Vector3.UP*1.1
    camera.position=center+(V(sin(yaw),0,cos(yaw))*cos(tilt)+Vector3.UP*sin(tilt))*distance
    camera.look_at(center)
    terrain_material.set_shader_parameter("eye",camera.position)
    terrain_material.set_shader_parameter("toward",-camera.global_basis.z)
    terrain_material.set_shader_parameter("clip_depth",maxf(0,distance-2.55))
    var daylight=clampf((sin((world.seconds/86400.-.25)*TAU)+.1)*1.8,0,1)
    sun_light.light_energy=.12+.81*daylight
    get_world_3d().environment.background_energy_multiplier=.08+.92*daylight

func _unhandled_input(e):
    if world.is_empty():return
    if e is InputEventKey and e.pressed and not e.echo:
        match e.keycode:
            KEY_F5,KEY_F9:
                drain()
                if child.has("stdio"):
                    menu_box.hide()
                    diary.hide()
                    inspector.hide()
                    roster.clear()
                    exchange([0,0,0,false,"save" if e.keycode==KEY_F5 else "load",0])
                    draw_field(0)
            KEY_E:toggle_actions()
            KEY_ENTER:commit()
            KEY_ESCAPE,KEY_SPACE:toggle_pause()
            KEY_F3:open_book(true)
            KEY_F4:
                quality=not quality
                update_quality()
                show_message("Full resolution and distant shadows" if quality else "Performance mode")
            KEY_J:open_book(false)
        return
    if e is InputEventMouseMotion and e.button_mask:
        yaw-=.006*e.relative.x
        tilt=clampf(tilt+.005*e.relative.y,.15,1.35)
    if e is InputEventMagnifyGesture:distance=clampf(distance/e.factor,3.5,10)
    if e is InputEventPanGesture:distance=clampf(distance+e.delta.y*.5,3.5,10)
    if e is InputEventMouseButton:
        if e.button_index==MOUSE_BUTTON_WHEEL_DOWN:distance=minf(10,distance*1.1)
        if e.button_index==MOUSE_BUTTON_WHEEL_UP:distance=maxf(3.5,distance/1.1)

func style(fill,border="42524c",radius=7):
    var box=StyleBoxFlat.new()
    box.bg_color=Color(fill)
    box.border_color=Color(border)
    box.set_border_width_all(1)
    box.set_corner_radius_all(radius)
    box.content_margin_left=6
    box.content_margin_right=6
    return box
func put(parent,node,x,y,w,h):
    parent.add_child(node)
    node.position=Vector2(x,y)
    node.size=Vector2(w,h)
    return node
func panel(parent,x,y,w,h):
    var box=put(parent,Panel.new(),x,y,w,h)
    box.add_theme_stylebox_override("panel",style("112324f5","5c6353",12))
    return box
func label(parent,txt,x,y,w,h,sz=14,color=IVORY,book=false):
    var item=put(parent,Label.new(),x,y,w,h)
    item.text=txt
    item.vertical_alignment=VERTICAL_ALIGNMENT_CENTER
    item.add_theme_color_override("font_color",color)
    item.add_theme_font_size_override("font_size",sz)
    if book:item.add_theme_font_override("font",preload("res://book.ttf"))
    return item
func decorate(b):
    b.add_theme_font_size_override("font_size",14)
    b.add_theme_color_override("font_color",IVORY)
    b.add_theme_stylebox_override("normal",style("223638"))
    b.add_theme_stylebox_override("hover",style("365050","d09e68"))
    b.add_theme_stylebox_override("pressed",style("78532d","efbd7f"))
    b.focus_mode=Control.FOCUS_NONE
    return b
func button(parent,txt,x,y,w,callable):
    var b=decorate(put(parent,Button.new(),x,y,w,34))
    b.text=txt
    b.pressed.connect(callable)
    return b
func menu(parent,items,x,y,w):
    var box=decorate(put(parent,OptionButton.new(),x,y,w,34))
    box.fit_to_longest_item=false
    for item in items:box.add_item(item)
    return box
func highlight(b,on):
    b.add_theme_stylebox_override("normal",style("784827","cb9254") if on else style("223638"))
func ground(pos):
    var r=pos.length()
    var y=clampf((r-18)*.07,0,1)*(1.4*sin(pos.x*.22)+.85*cos(pos.y*.29)+.092*(r-15))
    if Rect2(-13,-4,6.25,5).has_point(pos):y=.095
    return V(pos.x,y,pos.y)

func stamp(minutes):
    return "Day %d   ·   %02d:%02d"%[int(minutes/1440)+1,int(minutes/60)%24,int(minutes)%60]

func describe(s):
    var task={"eat":"eating","no food":"could not get food","work":"working","travel":"travelling","sleep":"sleeping"}.get(s.activity,s.activity)
    var site="market" if s.site==0 else ("workshop" if s.site==1 else "site %d"%s.site)
    if s.destination!=null:site+=" → %d"%s.destination
    return "%s   ·   %s\nHunger %d   Health %d   Coins %d   Bread %d   Stall stock %d"%[task,site,s.hunger,s.health,s.coins,s.bread,s.stock]

func difference(row):
    if row.minutes==0:return "Waiting for the next village minute."
    if row.count==0:return "No difference detected in %d village minutes."%row.minutes
    var f=row.first
    var summary=""
    if f["with"].activity=="no food" and f.without.activity=="eat":
        summary="%s missed a meal. Without your action, %s ate."%[f.who,f.who]
    if f["with"].activity=="eat" and f.without.activity=="no food":
        summary="%s ate. Without your action, %s missed a meal."%[f.who,f.who]
    if summary!="":summary+="\n"
    return summary+"%d of 49 differed over %d minutes.\nFirst difference   ·   %s   ·   %s\n\nWith your action\n%s\n\nWithout it\n%s"%[row.count,row.minutes,f.who,stamp(f.at),describe(f["with"]),describe(f.without)]

func records():
    if not diary.visible:return
    var lines=""
    for i in world.journal.size():
        var r=world.journal[i]
        lines+=stamp(r.at)+"\n"+r.text+"\n"
        if inspector.visible:
            lines+=r.detail+"\n\nReplay of your movements without this action"
            lines+=("   ·   tracking" if not i and world.tracking else "   ·   ended")
            lines+="\n"+difference(r.live)+"\n\nWhat if you stayed here for a day?   ·   forecast\n"+difference(r.forecast)+"\n"
        lines+="\n"
    if world.get("news","")!="":lines=world.news+"\n\n"+lines
    if lines=="":lines="No completed actions yet. Press E near Thomas or the bread stall."
    if world.omitted:lines+="%d older entries omitted."%world.omitted
    history.text=lines
    history.scroll_to_line(0)

func open_book(debug):
    if menu_box.visible or pause_box.visible or world.is_empty():return
    drain()
    if not world.has("journal") and child.has("stdio"):exchange([0,0,0,false,"",0])
    var close=diary.visible and inspector.visible==debug
    diary.visible=not close
    inspector.visible=debug and not close
    heading.text="Consequences    /    F3" if debug else "Your journal    /    J"
    note.text="We compare activity, location, destination, hunger and health each minute.\nThe live comparison ends at the next action or after a day." if debug else "Your last 12 actions this session. Press F3 for the simulation details.\nPress J or Escape to return to the village."
    details()
    records()
