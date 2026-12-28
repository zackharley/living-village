extends CanvasLayer

# The approach and return are local animation. Rust resolves one minute at contact.
var game
var bag
var card
var choices
var action
var hint
var notice
var entries=[]
var elapsed=-1.0
var duration=0.0
var focus_point=Vector3.ZERO
var start=Vector3.ZERO
var stop=Vector3.ZERO
var command=""
var remaining=0.0
var saved_speed=0
var waiting=false

func setup(scene):
    game=scene
    bag=game.button(self,"",24,108,300,open)
    card=game.panel(self,24,160,342,176)
    game.label(card,"Within reach",16,8,244,32,22,game.IVORY,true)
    game.button(card,"×",289,8,38,close)
    choices=game.menu(card,[],16,49,310)
    choices.item_selected.connect(select)
    hint=game.label(card,"",17,86,310,31,13,game.DIM)
    action=game.button(card,"",16,123,310,commit)
    game.highlight(action,true)
    notice=game.label(self,"",400,558,480,40,16,game.IVORY)
    notice.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    notice.add_theme_stylebox_override("normal",game.style("112324ef","ac905a"))
    notice.mouse_filter=Control.MOUSE_FILTER_IGNORE
    notice.visible=false
    card.visible=false

func busy():
    return elapsed>=0

func refresh():
    var p=game.world.person
    bag.text="E   ·   Nearby     |     %d coins     ·     %d loaves"%[p.coins,p.inventory[0]]
    bag.disabled=p.destination!=null or p.health<=0 or busy() or game.pulse.locked()
    if card.visible and choices.item_count==0:fill()

func add(title,verb,id,point,label,reason=""):
    entries.append([verb,id,point,label,reason])
    choices.add_item(title)

func fill():
    choices.clear()
    entries.clear()
    var w=game.world
    var p=w.person
    var feet=game.position_at(0)
    if p.site==1:
        add("Workshop door","latch",int(w.closed),Vector3(-9.75,.095,-1.5),"Open door" if w.closed else "Close door")
    if p.site==0:
        var why="No bread left" if w.stock==0 else ("Not enough coins" if p.coins<w.price else "")
        add("Bread stall   ·   %d loaves"%w.stock,"bread",int(w.price),feet,"Buy a loaf   ·   %d coin%s"%[w.price,"" if w.price==1 else "s"],why)
    if w.handling[0]:
        var loc=w.plane.location
        add("Carpenter’s plane","take",0 if loc.kind=="Bench" else int(loc.station)+1,game.tool.global_position,"Pick up plane")
    elif w.handling[1]:
        if w.handling[2]:add("Carpenter’s bench","bench",0,Vector3(-7.61,0,-3.35),"Return plane to bench")
        add("Plane in hand","put",0,feet,"Set down plane")
    elif w.plane.location.kind=="Using" and w.plane.location.actor in w.nearby:
        add("Carpenter’s plane","take",0,feet,"Pick up plane",game.who(w.plane.location.actor)+" is using the plane")
    for id in w.nearby:
        add(game.who(id),"give",int(id),game.position_at(id),"Give one coin","No coins left" if p.coins<1 else "")
    if entries.is_empty():add("No one within reach","",0,feet,"Interact","Try another location")
    select(0)

func select(index):
    var item=entries[index]
    choices.select(index)
    hint.text=item[4] if item[4]!="" else "Takes one minute   ·   Esc to cancel"
    action.text=item[3]
    action.disabled=item[4]!=""

func open(verb="",id=-1):
    if bag.disabled:return
    if not card.visible:
        choices.clear()
        saved_speed=game.speed
        game.speed=0
        card.visible=true
        game.walk_ui.refresh()
    notice.visible=false
    remaining=0
    for i in entries.size():
        if entries[i][0]==verb and (id<0 or entries[i][1]==id):
            select(i)
            return

func close():
    if not card.visible:return
    card.visible=false
    game.speed=saved_speed
    game.walk_ui.refresh()

func commit():
    if not card.visible or action.disabled:return
    var item=entries[choices.selected]
    command="interact %d %s"%[item[1],item[0]]
    start=game.position_at(0)
    focus_point=item[2]
    focus_point.y=start.y
    stop=focus_point.move_toward(start,.82)
    duration=maxf(.36,start.distance_to(stop)/3.2)
    elapsed=0
    card.visible=false
    notice.visible=true
    notice.text=action.text+"…"
    game.walk_ui.refresh()

func advance(dt):
    remaining=maxf(0,remaining-dt)
    if not busy():
        notice.visible=remaining>0
        return
    if waiting:return
    var before=elapsed
    elapsed+=dt
    if before<duration and elapsed>=duration:
        waiting=true
        game.submit_live(command)
        return
    finish_if_home()

func resolved():
    waiting=false
    notice.text=game.world.message
    finish_if_home()

func finish_if_home():
    if elapsed>=2*duration+.3:
        elapsed=-1
        remaining=3.5
        game.speed=saved_speed
        game.walk_ui.refresh()

func position_now():
    var u=clampf(minf(elapsed,2*duration+.3-elapsed)/duration,0,1)
    return start.lerp(stop,u)

func click(screen):
    if busy() or card.visible:return true
    if bag.disabled:return false
    var w=game.world
    if w.handling[0] or w.handling[1]:
        if hit(game.tool.global_position,screen,21):
            open("put" if w.handling[1] else "take")
            return true
    var best=38.0
    var actor=-1
    for id in w.nearby:
        var pos=game.agents[id].position
        if game.camera.is_position_behind(pos):continue
        var top=game.camera.unproject_position(pos+Vector3.UP*1.66)
        var bottom=game.camera.unproject_position(pos+Vector3.UP*.42)
        var dist=screen.distance_to(Geometry2D.get_closest_point_to_segment(screen,top,bottom))
        if dist<best:
            best=dist
            actor=int(id)
    if actor>=0:
        open("give",actor)
        return true
    if w.person.site==1 and hit(Vector3(-9.75,1,-1.5),screen,46):
        open("latch")
        return true
    return false

func hit(pos,screen,radius):
    return not game.camera.is_position_behind(pos) and game.camera.unproject_position(pos).distance_to(screen)<radius
