extends "res://valley.gd"

# The protocol sends one length-prefixed JSON view per command.
var child={}
var world={}
var selected=2
var observer_layer
var walking_mode=false
var reach=preload("res://reach.gd").new()
var walk_ui=preload("res://walk.gd").new()
var pulse=preload("res://pulse.gd").new()
var pace=12
var speed=0
var fraction=0.0
var target=SHOP
var yaw=.8
var tilt=.25
var distance=6.1
var tracking=true
var sun_light
var sidebar
var seed_field
var scenario
var roster
var timer
var status
var stats
var info
var banner
var tabs=[]
var tab=0
var play
var rates=[]
var slots
var load_button
var actions=[]
var commands=[]
var confirm_action=""
var dialog=ConfirmationDialog.new()
var pointer=Label.new()
var agents=[]
var scene_time=0.
var options=["control","witness","free","depart","discover","group","illness","intimidate","rumour","shut","lost","missing","lender","kit_race","job_race","credit","refused"]
const GOLD=Color("f6c27e")
const IVORY=Color("fff0d5")
const DIM=Color("a6bcb6")
var shop=preload("res://workshop.gd").new()
var door_button
var door_text
var preview
var route_marks=MultiMeshInstance3D.new()
var last_path=[]
func draw_path():
    var path=world.home_path
    var label_text="Home"
    if path==null and world.person.destination!=null:
        path=world.cast[selected][7]
        label_text="Trip"
    preview.disabled=path==null
    preview.text="Route" if path==null else label_text+" · %d min"%path[0][2]
    route_marks.visible=preview.button_pressed and path!=null
    highlight(preview,route_marks.visible)
    if not route_marks.visible or last_path==path:return
    last_path=path
    var markers=[]
    for k in range(1,path.size()):
        var a=Vector2(path[k-1][0],path[k-1][1])
        var b=Vector2(path[k][0],path[k][1])
        var count=maxi(1,ceili(a.distance_to(b)/.38))
        for j in count:
            var pos=ground(a.lerp(b,float(j)/count))+Vector3.UP*.075
            markers.append(Transform3D(Basis.IDENTITY,pos))
    var mm=MultiMesh.new()
    mm.transform_format=MultiMesh.TRANSFORM_3D
    var dot=CylinderMesh.new()
    dot.top_radius=.082
    dot.bottom_radius=.082
    dot.height=.046
    var gold=StandardMaterial3D.new()
    gold.shading_mode=BaseMaterial3D.SHADING_MODE_UNSHADED
    gold.albedo_color=Color("ffcf59")
    dot.material=gold
    mm.mesh=dot
    mm.instance_count=markers.size()
    for j in markers.size():mm.set_instance_transform(j,markers[j])
    route_marks.multimesh=mm

var tool
var tool_controls
var handling=[]
var tool_caption
var track_tool=false
func tool_state():
    var loc=world.plane.location
    match loc.kind:
        "Bench":return "On the workbench"
        "Using":return "In use by "+who(loc.actor)
        "Carried":return "Carried by "+who(loc.actor)
        _:return "Dropped at "+world.places[loc.site]
func inspect_plane():
    show_tab(3)
    tracking=false
    track_tool=true
    distance=3.15
    tilt=1.12
    yaw=.08
func tool_details():
    var p=world.plane
    var txt=heading("CARPENTER’S PLANE")
    txt+=tool_state()+"\nOwner    "+who(p.owner)+"\n"
    if world.kit_user!=null:txt+="Kit in use by "+who(world.kit_user)+"\n"
    if p.found!=null:txt+="Found by    "+who(p.found)+"\n"
    txt+="\n"+heading("WORKSHOP   /   SINCE DAY 0")
    txt+="%d boards   ·   %d shifts\n%d attempts blocked by tool access\n\n"%[world.boards,p.shifts,p.missed]
    txt+=heading("TOOL HISTORY")
    for j in range(p.log.size()-1,-1,-1):
        var entry=p.log[j]
        var cause="   ·   #%d"%entry[3] if entry[3]>0 else ""
        txt+="[color=#a6bcb6]"+stamp(entry[0])+cause+"[/color]\n"+who(entry[1])+" "+entry[2]+".\n\n"
    if p.changes>p.log.size():txt+="%d older entries expired"%[p.changes-p.log.size()]
    return txt
func position_tool():
    var loc=world.plane.location
    tool.rotation=Vector3.ZERO
    match loc.kind:
        "Bench":
            tool.position=V(-7.61,1.081,-3.35)
            tool.rotation.y=1.28
        "Floor":
            tool.position=ground(Vector2(world.floor[0],world.floor[1]))+V(.06,.03,.66)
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
                    a.arms[j].get_child(1).rotation.x=-.72
                tool.global_transform=a.global_transform*Transform3D(Basis.IDENTITY,V(0,.91,.55+.095*stroke))
            else:
                var elbow=a.arms[1].get_child(1)
                tool.global_transform=elbow.global_transform*Transform3D(Basis.IDENTITY,V(0,-.49,.15))

func _ready():
    Engine.max_fps=60

    lighting()
    sun_light=get_child(0)
    var plan=JSON.parse_string(FileAccess.get_file_as_string("res://streets.json"))
    terrain(int(plan.skip))
    add_child(shop)
    shop.build(plan)
    tool=shop.make_plane()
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
    interface_setup()
    add_child(walk_ui)
    walk_ui.setup(self)
    add_child(reach)
    reach.layer=2
    reach.setup(self)
    var path=OS.get_executable_path().get_base_dir().path_join("../Helpers/village").simplify_path()
    if OS.has_feature("editor"):
        path=ProjectSettings.globalize_path("res://../target/release/village").simplify_path()
    if FileAccess.file_exists(path):
        child=OS.execute_with_pipe(path,["observer"])
    if not request("view"):
        return
    highlight(rates[0],true)
    status.text="Paused   •   Select a villager or run the clock"
    switch_mode()
    update_scene(0)

func switch_mode():
    if walking_mode and (world.person.destination!=null or reach.busy()):return
    if walking_mode and pulse.locked():return
    reach.close()
    if walking_mode and not sync_play():return
    reach.remaining=0
    seed_field.release_focus()
    pause()
    walking_mode=not walking_mode
    observer_layer.visible=not walking_mode
    walk_ui.visible=walking_mode
    reach.visible=walking_mode
    dragging=false
    fraction=0
    selected=0 if walking_mode else 2
    preview.button_pressed=false
    locate()
    if walking_mode:
        speed=pace
        yaw=.12
        distance=6.2
        tilt=.43
        walk_ui.destination.clear()
        walk_ui.origin=-1
    request("view")
    if walking_mode and world.person.site==1:
        tilt=.69
        distance=6.6
    update_scene(0)

func _exit_tree():
    if pulse.pending():pulse.collect()
    if child.has("stdio"):
        child.stdio.close()
func failed():
    speed=0
    child={}
    status.text="Simulation offline"
    if has_node("Offline"):return false
    var alert=AcceptDialog.new()
    alert.name="Offline"
    add_child(alert)
    alert.title="Simulation unavailable"
    alert.dialog_text="Could not start the Rust simulation. Keep the app bundle intact.\nIn the editor, run cargo build --release in the project root first."
    alert.popup_centered()
    return false
# Live play never waits in _process. F3 is a barrier before developer commands.
func sync_play():
    if pulse.pending() and not accept_reply(pulse.collect(),"pulse"):return false
    if pulse.credit>0:
        var units=pulse.credit
        pulse.credit=0
        if not request("pulse %d"%units):return false
    return true

func submit_live(command=""):
    if not child.has("stdio"):return failed()
    if command!="":
        if pulse.locked():return false
        pulse.next_command=command
    if not pulse.pending() and pulse.due(world,speed):
        if not pulse.submit(child.stdio):return failed()
    return true

func poll_live():
    if pulse.pending() and not pulse.thread.is_alive():
        var action=pulse.command
        var reply=pulse.collect()
        if not reply is Dictionary:
            failed()
            return
        accept_reply(reply,action)
        if action.begins_with("interact"):reach.resolved()
        if action.begins_with("walk") and world.ok:
            speed=pace
            walk_ui.refresh()

func request(command):
    if not child.has("stdio"):return failed()
    if pulse.pending():return false
    return accept_reply(pulse.exchange(child.stdio,"%d %s"%[selected,command]),command)

func accept_reply(reply,command):
    if not reply is Dictionary:return failed()
    world=reply
    fraction=world.phase/3600.0
    if world.message!="":
        status.text=world.message
        status.modulate=IVORY if world.ok else Color("ffab89")
    if world.ok and command.begins_with("save"):
        saved_cases[slots.selected]=active_case
    if world.ok and (command.begins_with("load") or command.begins_with("new")):
        track_tool=false
        active_case=saved_cases[slots.selected] if command.begins_with("load") else scenario.selected
        scenario.select(active_case)
        seed_field.text=world.seed
        pulse.residue=0.0
        tracking=true
        info.scroll_to_line(0)
    refresh()
    return world.ok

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
func interface_setup():
    var layer=CanvasLayer.new()
    observer_layer=layer
    add_child(layer)
    button(layer,"F3   ·   Play",783,94,117,switch_mode)
    var top=panel(layer,18,16,882,66)
    label(top,"The Living Village",18,7,225,32,26,IVORY,true)
    label(top,"O B S E R V E R     /     M 2 3",19,38,210,18,11,GOLD)
    label(top,"Seed",250,15,48,34,14,DIM)
    seed_field=put(top,LineEdit.new(),294,15,108,35)
    seed_field.text="7"
    seed_field.max_length=18
    seed_field.text_submitted.connect(func(_x):seed_field.release_focus(); generate())
    scenario=menu(top,["Workshop • calm","Witnessed killing","Daily life","Killer leaves","Discovery","Group witnesses","Illness","Intimidation","Rumour","Closed door","Plane at market","Plane withheld","Borrow a plane","Last tool kit","One day job","A trusted smith","Credit refused"],412,15,215)
    button(top,"New village",638,15,125,generate)
    button(top,"Overview",773,15,94,overview)
    var controls=panel(layer,18,94,500,52)
    door_text=label(controls,"",14,8,174,36,14,GOLD)
    door_button=button(controls,"Shut",188,9,78,act.bind("door"))
    door_button.tooltip_text="Change the workshop partition before an incident"
    button(controls,"View",274,9,72,view_shop)
    add_child(route_marks)
    preview=button(controls,"Route",354,9,134,draw_path)
    preview.toggle_mode=true
    preview.tooltip_text="Preview the route home or the full trip in progress"
    plan_bar=panel(layer,18,521,624,77)
    plan_title=label(plan_bar,"",15,8,435,24,13,GOLD)
    plan_status=label(plan_bar,"",15,34,445,32,17,IVORY,true)
    plan_status.clip_text=true
    next_step=button(plan_bar,"Next",465,21,144,next_decision)
    plan_bar.visible=false
    tool_controls=panel(layer,18,527,434,72)
    tool_caption=label(tool_controls,"",14,3,408,24,14,GOLD)
    for j in 3:
        handling.append(button(tool_controls,["Pick up","Drop","To bench"][j],12+j*103,30,96,act.bind(["pickup","drop","return"][j])))
    button(tool_controls,"Locate",321,30,100,inspect_plane)
    tool_controls.visible=false
    sidebar=panel(layer,916,16,346,688)
    label(sidebar,"V I L L A G E R",18,11,160,26,12,GOLD)
    roster=menu(sidebar,[],17,44,212)
    roster.item_selected.connect(select_person)
    button(sidebar,"Find",238,44,90,locate)
    banner=label(sidebar,"",18,86,312,30,19,IVORY,true)
    stats=label(sidebar,"",18,117,312,27,13,DIM)
    for i in 4:
        tabs.append(button(sidebar,["Profile","Decisions","Village","Plane"][i],[17,92,184,261][i],154,[70,87,72,68][i],show_tab.bind(i)))
    info=put(sidebar,RichTextLabel.new(),18,202,311,280)
    info.bbcode_enabled=true
    info.add_theme_font_size_override("normal_font_size",14)
    info.add_theme_color_override("default_color",IVORY)
    info.add_theme_constant_override("line_separation",4)
    label(sidebar,"I N T E R V E N E",18,489,250,24,12,GOLD)
    commands=["go","gift","rumour","injure","kill","shortage"]
    for i in 6:
        actions.append(button(sidebar,["Visit site","Give coin","Spread lie","Injure","Kill","Bread loss"][i],17+105*(i%3),521+40*(i/3),100,act.bind(commands[i])))
    actions[2].tooltip_text="Use the player’s evidence to blame Margaret. Requires listener trust."
    actions[5].tooltip_text="Remove all market bread. Households keep their stores."
    label(sidebar,"S E S S I O N    S N A P S H O T S",18,604,310,24,11,GOLD)
    slots=menu(sidebar,["1","2","3","4","5","6"],17,637,171)
    slots.item_selected.connect(func(_i):refresh())
    button(sidebar,"Save",195,637,62,act.bind("save"))
    load_button=button(sidebar,"Load",264,637,65,act.bind("load"))
    var lower=panel(layer,18,610,882,94)
    timer=label(lower,"",17,7,170,40,22,IVORY,true)
    back_button=button(lower,"Back",195,12,67,rewind)
    back_button.tooltip_text="Restore a recent action or time checkpoint"
    play=button(lower,"Run",268,12,82,toggle)
    for i in 3:
        rates.append(button(lower,["1×","5×","30×"][i],359+i*61,12,54,set_rate.bind([1,5,30][i])))
    for i in 4:
        button(lower,["+1 min","+1 hr","+1 day","+30 d"][i],550+i*80,12,74,jump.bind([1,60,1440,43200][i]))
    status=label(lower,"",18,52,495,30,14,GOLD)
    var tips=label(lower,"WASD   Move     •     Drag   Orbit     •     Scroll   Zoom",490,52,374,30,13,DIM)
    tips.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
    put(layer,pointer,0,0,150,29)
    pointer.add_theme_stylebox_override("normal",style("112324ec","e0b47a",12))
    pointer.add_theme_color_override("font_color",GOLD)
    pointer.add_theme_font_size_override("font_size",14)
    pointer.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    pointer.vertical_alignment=VERTICAL_ALIGNMENT_CENTER
    pointer.visible=false
    add_child(dialog)
    dialog.confirmed.connect(func():request(confirm_action))

var saved_cases=[0,0,0,0,0,0]
var active_case=0
var new_run=true
var back_button
var rate=1
func set_rate(value):
    rate=value
    if not speed:new_run=true
    speed=value
    play.text="Pause"
    status.text="%d simulated min / sec"%value
    status.modulate=IVORY
    for i in 3:highlight(rates[i],value==[1,5,30][i])
func pause():
    speed=0
    play.text="Run"
    status.text="Paused"
    status.modulate=IVORY
func toggle():
    if speed:pause()
    else:set_rate(rate)
func rewind():
    pause()
    pulse.residue=0.0
    request("back")
func jump(minutes):
    pause()
    fraction=0
    request("step %d"%minutes)
func generate():
    pause()
    if not seed_field.text.is_valid_int() or int(seed_field.text)<0:
        status.text="Enter a positive integer seed"
        return
    selected=5 if scenario.selected>=15 else 2
    request("new %d %s"%[int(seed_field.text),options[scenario.selected]])
    if scenario.selected>=10:show_tab(1)
    locate()
func select_person(id):
    selected=id
    request("view")
    info.scroll_to_line(0)
    locate()
func view_shop():
    track_tool=false
    tracking=false
    target=V(-9.875,0,-1.5)
    distance=9.4
    yaw=.24
    tilt=.97
func locate():
    track_tool=false
    tracking=true
    distance=6.1
    tilt=.25
    yaw=.8
    if world.person.site==1:
        distance=8.8
        yaw=.22
        tilt=.93
func overview():
    track_tool=false
    tracking=false
    target=V(0,0,0)
    distance=37
    yaw=0
    tilt=.98
func show_tab(i):
    if i!=3:track_tool=false
    tab=i
    info.scroll_to_line(0)
    refresh()
func act(cmd):
    pause()
    var command=cmd
    if cmd in ["save","load"]:command+=" %d"%slots.selected
    if cmd in ["kill","injure","shortage"] or (cmd=="save" and world.slots[slots.selected]!=null):
        confirm_action=command
        dialog.title="Confirm intervention"
        dialog.dialog_text={"kill":"Kill "+world.person.name+"?","injure":"Injure "+world.person.name+"? A wound can be fatal.","shortage":"Remove all bread from the market?","save":"Replace this session snapshot?"}[cmd]
        dialog.popup_centered()
    else:request(command)

func stamp(time):
    var minutes=int(time)
    return "Day %d   ·   %02d:%02d"%[minutes/1440,minutes/60%24,minutes%60]
func who(id):
    return "Unknown" if id==null else world.cast[id][0]
func heading(txt):
    return "[color=#efbb78]"+txt+"[/color]\n"
var plan_bar
var plan_title
var plan_status
var next_step
func next_worker():
    if active_case>=13 and selected in [2,5]:
        var other=7-selected
        if world.cast[other][3]>0 and world.cast[other][3]<world.cast[selected][3]:
            return other
    return selected
func next_decision():
    var worker=next_worker()
    if worker!=selected:select_person(worker)
    var wait_minutes=int(world.cast[selected][3])
    if wait_minutes>0:jump(wait_minutes)
func refresh_plan():
    var plan=world.recovery
    plan_bar.visible=tab==1 and plan!=null
    if not plan_bar.visible:return
    plan_title.text=world.person.name.to_upper()+"    /    EARN A WAGE    /    "+("FINISHED" if plan.phase=="Idle" else plan.phase.to_upper())
    plan_status.text=plan.trace[-1][1]
    if plan.trace.size()>1 and plan.trace[-2][0]==plan.trace[-1][0] and plan.trace[-2][1].begins_with("Repaid"):
        plan_status.text=plan.trace[-2][1]+" Shift restored."
    var due=int(world.cast[next_worker()][3])
    next_step.disabled=due<=0
    next_step.text="Next   +%d min"%due if due else "No turn"
func market_details():
    var txt=heading("MARKET   /   "+("JOB OPEN" if world.job_open else "NO VACANCY"))
    txt+="Tool kits   %d   ·   Price   %d\n"%[world.tools,world.tool_price]
    if world.last_job!=null and not world.job_open:
        txt+="Hired   "+who(world.last_job[1])+"\n"
    if world.advance!=null:txt+="[color=#efbb78]Owes "+who(world.advance[0])+" one coin[/color]\n"
    if world.job=="smith":txt+="Hammer   %d shifts left\n"%(world.hammer_life-int(world.wear if world.wear!=null else 0))
    if active_case>=13:
        for id in [2,5]:
            txt+=who(id)+"   ·   "+world.cast[id][6].capitalize()+"\n"
    return txt+"\n"
func plan_details():
    var plan=world.recovery
    if plan==null:return ""
    var txt=market_details()+heading(world.job.to_upper()+"   /   "+("LAST PLAN" if plan.phase=="Idle" else "ACTIVE PLAN"))
    txt+="Shifts restored   %d   ·   Loans   %d\nKits bought   %d   ·   Day jobs   %d\n"%[plan.recovered,plan.borrowed,plan.bought,plan.labour]
    if plan.repaid:txt+="[color=#efbb78]Advances repaid   %d[/color]\n"%plan.repaid
    if plan.lead!=null:
        txt+="Lead   "+world.places[plan.lead.site]+" via "+who(plan.lead.source)+"\n"
    if plan.options.size():
        txt+="\n"+heading("LAST OPTIONS")
        for option in plan.options:txt+="%s    %d\n"%option
    txt+="\n"+heading("PLAN HISTORY")
    for j in range(plan.trace.size()-1,-1,-1):
        var row=plan.trace[j]
        txt+="[color=#a6bcb6]"+stamp(row[0])+"[/color]\n"+row[1]+"\n"
    if plan.omitted:txt+="%d older entries expired\n"%plan.omitted
    return txt+"\n"
func details():
    if tab==3:return tool_details()
    var p=world.person
    var s=world.situation
    var text=""
    if tab==0:
        text=heading("CONDITION")
        text+="Health   %d     Hunger   %d     Fatigue   %d\nFear   %d     Coins   %d     Bread   %d\n"%[p.health,p.hunger,p.fatigue,p.emotions[0],p.coins,p.inventory[0]]
        text+="Home   "+world.places[p.home]+"\nEmployer   "+("None" if p.employer==null else who(p.employer))+"\n"
        if s and s.shock_until>world.time:text+="In shock until "+stamp(s.shock_until)+"\n"
        text+="\n"+heading("KNOWLEDGE")
        if s and s.get("noise"):
            text+="Heard a crash   ·   "+stamp(s.noise[0])+"\n"
        if p.beliefs.is_empty():text+="No known victim or suspect.\n"
        for m in p.beliefs:
            text+="%s  ·  %d%% confidence\n%s via %s • suspect %s\n"%[stamp(m.at),m.confidence,who(m.victim),m.via,who(m.suspect)]
        text+="\n"+heading("RELATIONSHIPS   /   TRUST   /   DUTY")
        for tie in p.ties:text+="%s     %d     %d\n"%[who(tie.other),tie.trust,tie.obligation]
    elif tab==1:
        if s and s.response:
            var r=s.response
            text+=heading("LAST RESPONSE   /   "+r.choice.to_upper())
            text+=r.reason+"\n"
            for i in 4:text+="%s    %d\n"%[["Flee","Freeze","Call for help","Report immediately"][i],r.candidates[i]]
            text+="\n"
        text+=plan_details()
        text+=heading("LAST ROUTINE SCORES")
        text+="Sleep %d   Eat %d   Work %d\nVisit %d   Report %d   Seek %d\n"%p.goals
        if s and s.work_reason:text+=s.work_reason+"\n"
        text+="\n"+heading("RECENT EVENTS   /   UP TO 12")
    else:
        text=heading("MARKET   /   SEED "+world.seed)
        text+="%d bread   ·   %d coin each\n%d reports retained\nPlayer at %s\n\n"%[world.stock,world.price,world.reports,world.places[world.cast[0][1]]]
        text+=heading("CHRONICLE   /   LATEST 16")
    if tab!=0:
        var records=world.events if tab==2 else world.history
        if world.dropped>0:text+="%d older world events expired\n"%world.dropped
        if records.is_empty():text+="No recorded events yet."
        for e in records:
            text+="[color=#a6bcb6]#%d   %s[/color]\n%s  ·  %s"%[e.id,stamp(e.at),who(e.actor),e.kind]
            if e.target!=null:text+=" → "+who(e.target)
            if e.get("blocked"):text+="\n"+e.blocked
            if e.parents.size():text+="\nCauses  "+str(e.parents)
            text+="\n\n"
    return text
func refresh():
    if world.is_empty():return
    if walking_mode:
        route_marks.visible=false
        shop.set_shut(world.closed)
        walk_ui.refresh()
        daylight_update()
        return
    back_button.disabled=world.undo==0
    draw_path()
    shop.set_shut(world.closed)
    door_button.text="Open" if world.closed else "Shut"
    door_text.text="Workshop   /   "+("Door shut" if world.closed else "Door open")
    timer.text=stamp(world.time)
    if roster.item_count==0:
        for c in world.cast:roster.add_item(c[0])
    for i in world.cast.size():
        var c=world.cast[i]
        roster.set_item_text(i,c[0]+("   †" if c[4]<=0 else ""))
    roster.select(selected)
    var p=world.person
    banner.text="%s   ·   %d   ·   %s"%[p.name,p.age,world.job.capitalize() if selected else "Player"]
    stats.text=p.activity.capitalize()+"   ·   "+world.places[p.site]
    if p.destination!=null:
        stats.text=p.activity.capitalize()+" → "+world.places[p.destination]+"   ·   %d min"%world.cast[selected][3]
    else:
        stats.text=p.activity.capitalize()+"   ·   "+world.room
    for i in 4:highlight(tabs[i],i==tab)
    tool_controls.visible=tab==3
    tool_caption.text="Handling as "+p.name+"    /    "+tool_state()
    for j in 3:handling[j].disabled=not world.handling[j]
    refresh_plan()
    var txt=details()
    if txt!=info.text:
        var scroll=info.get_v_scroll_bar().value
        info.text=txt
        info.get_v_scroll_bar().set_deferred("value",scroll)
    for i in 6:
        var snap=world.slots[i]
        slots.set_item_text(i,"%d   "%(i+1)+("Empty" if snap==null else stamp(snap[1])))
        if snap!=null:slots.set_item_tooltip(i,"Seed "+snap[0])
    load_button.disabled=world.slots[slots.selected]==null
    for i in range(1,5):actions[i].disabled=not world.local
    actions[0].disabled=p.destination!=null or p.site==world.cast[0][1]
    actions[5].disabled=world.stock==0
    pointer.text=p.name+"   ·   "+p.activity.capitalize()
    daylight_update()

func daylight_update():
    var daylight=clampf((sin((world.time/1440.-.25)*TAU)+.1)*1.8,0,1)
    sun_light.light_energy=.12+.81*daylight
    sun_light.rotation_degrees=V(-18-18*daylight,55,0)
    var env=get_world_3d().environment
    env.ambient_light_energy=.32+.14*daylight
    env.background_energy_multiplier=.08+.92*daylight
    env.fog_light_color=Color("26394f").lerp(Color("a7bbc5"),daylight)

func position_at(i):
    var c=world.cast[i]
    var path=c[7]
    var left=maxf(0,c[3]-fraction)
    if i==0 and world.remaining!=null:
        left=maxf(0,(world.remaining-pulse.sent-pulse.credit)/3600.0)
    var pos=Vector2(path[-1][0],path[-1][1])
    for j in range(1,path.size()):
        var a=path[j-1]
        var b=path[j]
        if left>=b[2]:
            var u=clampf((a[2]-left)/maxf(.0001,a[2]-b[2]),0,1)
            pos=Vector2(a[0],a[1]).lerp(Vector2(b[0],b[1]),u)
            break
    return ground(pos)
func ground(pos):
    var r=pos.length()
    var y=clampf((r-18)*.07,0,1)*(1.4*sin(pos.x*.22)+.85*cos(pos.y*.29)+.092*(r-15))
    if Rect2(-13,-4,6.25,5).has_point(pos):y=.095
    return V(pos.x,y,pos.y)
func update_scene(dt):
    if world.is_empty():return
    if speed:scene_time+=dt
    for i in agents.size():
        var a=agents[i]
        var c=world.cast[i]
        a.visible=c[5]
        if not a.visible:continue
        var pos=reach.position_now() if i==0 and reach.busy() else position_at(i)
        if c[2]==null and c[1]==1 and i<3:a.face=[-1.8,.6,1.25][i]
        a.rotation.z=0
        a.pose(pos,scene_time,dt if a.last.distance_to(pos)<.85 else 0)
        if c[4]==0:
            a.rotation.z=PI/2
            a.position.y+=.23
    position_tool()
    if tracking:target=agents[selected].position
    if track_tool:target=tool.global_position-Vector3.UP*1.10
    var right=V(cos(yaw),0,-sin(yaw))
    var forward=V(sin(yaw),0,cos(yaw))
    var center=target+V(0,1.12,0)+right*distance*(0.0 if walking_mode else .216)
    camera.position=center+(forward*cos(tilt)+Vector3.UP*sin(tilt))*distance
    camera.look_at(center)
    terrain_material.set_shader_parameter("eye",camera.position)
    terrain_material.set_shader_parameter("toward",-camera.global_basis.z)
    terrain_material.set_shader_parameter("clip_depth",maxf(0,distance-2.55))

    if walking_mode:
        walk_ui.frame()
        return
    var head=agents[selected].position+V(0,2.16 if world.person.health>0 else .7,0)
    if track_tool:
        head=tool.global_position+Vector3.UP*.78
        pointer.text="Carpenter’s plane"
    else:pointer.text=world.person.name+"   ·   "+world.person.activity.capitalize()
    var screen=camera.unproject_position(head)
    pointer.visible=(track_tool or agents[selected].visible) and not camera.is_position_behind(head) and Rect2(100,115,723,490).has_point(screen)
    pointer.position=screen-Vector2(pointer.size.x*.5,30)
func _process(dt):
    if world.is_empty():return
    if walking_mode:
        poll_live()
        if not child.has("stdio"):return
        var interacting=reach.busy()
        reach.advance(dt)
        if not interacting and speed and not pulse.locked():
            pulse.accrue(dt,speed)
        submit_live()
        # Interpolate only to the next unconfirmed NPC decision boundary.
        fraction=minf(.999999,(world.phase+pulse.sent+pulse.credit)/3600.0)
        update_scene(dt)
        return
    if speed:
        # Developer playback preserves the sub-minute offset on entry. Send a
        # partial minute first so NPCs move on the original calendar boundary.
        fraction+=dt*speed
        var advance=mini(43200,floori(fraction+1e-8))
        if advance>0:
            var rest=maxf(0,fraction-advance)
            if world.phase>0:
                request("pulse %d"%(advance*3600-world.phase))
            else:
                request(("step " if new_run else "tick ")+str(advance))
            fraction=rest
            new_run=false
    if not walking_mode and not seed_field.has_focus() and not dialog.visible:
        var move=Vector2(int(Input.is_key_pressed(KEY_D))-int(Input.is_key_pressed(KEY_A)),int(Input.is_key_pressed(KEY_S))-int(Input.is_key_pressed(KEY_W)))
        if move.length()>0:
            tracking=false
            track_tool=false
            move=move.normalized().rotated(-yaw)*dt*distance*.74
            target+=V(move.x,0,move.y)
            target=target.clamp(V(-45,0,-35),V(45,0,32))
    update_scene(dt)
var dragged=0.
var dragging=false
func _unhandled_input(e):
    if world.is_empty() or dialog.visible:return
    if seed_field.has_focus() and e is InputEventKey:return
    if e is InputEventKey and e.pressed and not e.echo:
        if walking_mode:
            if reach.busy() or pulse.locked():return
            if reach.card.visible:
                if e.keycode in [KEY_ESCAPE,KEY_E]:reach.close()
                elif e.keycode==KEY_ENTER:reach.commit()
                return
            if e.keycode==KEY_E:
                reach.open()
                return
        if e.keycode==KEY_F3:
            switch_mode()
            return
        if walking_mode:
            match e.keycode:
                KEY_SPACE:walk_ui.toggle_time()
                KEY_1,KEY_2,KEY_3,KEY_4:walk_ui.choose_pace(e.keycode-KEY_1)
                KEY_A,KEY_LEFT:walk_ui.cycle(-1)
                KEY_D,KEY_RIGHT:walk_ui.cycle(1)
                KEY_W,KEY_ENTER,KEY_UP:walk_ui.depart()
            return
        if e.keycode==KEY_SPACE:toggle()
        if e.keycode==KEY_F:locate()
        if e.keycode==KEY_O:overview()
    if e is InputEventMagnifyGesture:distance=clampf(distance/e.factor,3.5,64)
    if e is InputEventPanGesture:distance=clampf(distance+e.delta.y*.5,3.5,64)
    if e is InputEventMouseButton:
        if e.button_index==MOUSE_BUTTON_WHEEL_DOWN:distance=minf(64,distance*1.12)
        if e.button_index==MOUSE_BUTTON_WHEEL_UP:distance=maxf(3.5,distance/1.12)
        if e.button_index in [MOUSE_BUTTON_LEFT,MOUSE_BUTTON_RIGHT]:
            dragging=e.pressed
            if dragging:dragged=0
            elif dragged<5 and e.button_index==MOUSE_BUTTON_LEFT:
                if walking_mode:
                    if not reach.click(e.position):walk_ui.click_road(e.position)
                else:pick(e.position)
    if e is InputEventMouseMotion and dragging and e.button_mask:
        dragged+=e.relative.length()
        yaw-=.006*e.relative.x
        tilt=clampf(tilt+.005*e.relative.y,.08,1.48)
    if walking_mode:distance=clampf(distance,3.5,10)
func pick(pos):
    seed_field.release_focus()
    if not camera.is_position_behind(tool.global_position) and pos.distance_to(camera.unproject_position(tool.global_position))<14:
        inspect_plane()
        return
    var best=INF
    var found=-1
    for i in agents.size():
        var a=agents[i]
        if not a.visible or camera.is_position_behind(a.position):continue
        var foot=camera.unproject_position(a.position)
        var head=camera.unproject_position(a.position+Vector3.UP*1.86)
        var delta=pos.distance_to(Geometry2D.get_closest_point_to_segment(pos,foot,head))
        if delta<maxf(10,foot.distance_to(head)*.2) and delta<best:
            best=delta
            found=i
    if found>=0:select_person(found)
