extends CanvasLayer

# Player controls have no access to the Observer command buttons.
var game
var place
var clock_label
var destination
var leave
var walk
var pause_button
var caption
var nearby
var progress
var total=0
var origin=-1
var marker
var pace_menu
const PACES=[1,12,60,120]

func setup(scene):
    game=scene
    marker=game.label(self,"",0,0,195,32,14,game.GOLD)
    marker.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    marker.add_theme_stylebox_override("normal",game.style("112324ec","ac905a"))
    marker.mouse_filter=Control.MOUSE_FILTER_IGNORE
    marker.visible=false
    var plaque=game.panel(self,24,22,300,78)
    place=game.label(plaque,"",18,6,270,36,26,game.IVORY,true)
    clock_label=game.label(plaque,"",19,42,267,24,14,game.GOLD)
    leave=game.button(self,"F3   ·   Observer",1106,22,150,game.switch_mode)
    leave.tooltip_text="Developer tools become available at the end of a walk."
    pace_menu=game.menu(self,["1×   Real time","12×   Normal","60×   Quick","120×   Fast"],925,22,168)
    pace_menu.select(1)
    pace_menu.item_selected.connect(choose_pace)
    pace_menu.tooltip_text="Keys 1–4 change village speed. Space pauses."
    var bar=game.panel(self,340,616,600,84)
    destination=game.menu(bar,[],54,12,223)
    destination.item_selected.connect(func(_i):refresh())
    game.button(bar,"‹",13,12,34,cycle.bind(-1))
    game.button(bar,"›",284,12,34,cycle.bind(1))
    walk=game.button(bar,"Walk",328,12,151,depart)
    game.highlight(walk,true)
    pause_button=game.button(bar,"Pause",488,12,98,toggle_time)
    caption=game.label(bar,"",16,50,570,25,13,game.DIM)
    caption.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    progress=game.put(bar,ProgressBar.new(),15,48,568,4)
    progress.show_percentage=false
    progress.custom_minimum_size=Vector2(0,4)
    progress.add_theme_stylebox_override("background",game.style("213130","213130",2))
    progress.add_theme_stylebox_override("fill",game.style("e1b574","e1b574",2))
    progress.size.y=4
    nearby=game.label(self,"",0,0,230,32,14,game.IVORY)
    nearby.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
    nearby.add_theme_stylebox_override("normal",game.style("112324e8","ac905a"))
    nearby.mouse_filter=Control.MOUSE_FILTER_IGNORE

func cycle(direction):
    if destination.disabled:return
    var i=posmod(destination.selected+direction,destination.item_count)
    if i==origin:i=posmod(i+direction,destination.item_count)
    destination.select(i)
    refresh()

func choose_pace(index):
    if pace_menu.disabled:return
    pace_menu.select(index)
    game.pace=PACES[index]
    if game.speed:game.speed=game.pace
    refresh()

func toggle_time():
    if pause_button.disabled:return
    game.speed=0 if game.speed else game.pace
    refresh()

func depart():
    if walk.disabled:return
    var dest=destination.selected
    total=game.world.routes[dest][2]
    if game.submit_live("walk %d"%dest):
        refresh()

func refresh():
    var w=game.world
    var p=w.person
    game.reach.refresh()
    var walking=p.destination!=null
    var locked=game.reach.card.visible or game.reach.busy() or game.pulse.locked()
    pace_menu.disabled=locked
    if destination.item_count==0:
        for name_of_site in w.places:destination.add_item(name_of_site)
    if origin!=int(p.site):
        if origin>=0:destination.set_item_disabled(origin,false)
        origin=int(p.site)
        destination.set_item_disabled(origin,true)
        destination.select(0 if origin!=0 else 1)
    update_clock()
    place.text="To "+w.places[p.destination] if walking else w.places[origin]
    pause_button.text="Pause" if game.speed else "Resume"
    destination.disabled=walking or locked
    pause_button.disabled=locked
    leave.disabled=walking or locked
    walk.disabled=walking or locked or p.health<=0
    progress.visible=walking
    if walking:
        walk.text="%d min left"%w.cast[0][3]
        caption.text="On the road from "+w.places[origin]+"   ·   Drag to look around   ·   Space to pause"
    else:
        walk.text="Walk   ·   %d min"%w.routes[destination.selected][2]
        caption.text="A / D   Choose road      W   Walk      Space   Pause      Drag   Orbit      Scroll   Zoom"

func update_clock():
    var w=game.world
    var second=int(game.fraction*60)
    clock_label.text=game.stamp(w.time)+":%02d"%second+("   ·   Paused" if not game.speed else "")

func frame():
    update_clock()
    var w=game.world
    nearby.visible=false
    marker.visible=false
    if game.reach.busy() or game.reach.card.visible:return
    if w.person.destination!=null:
        var left=maxf(0,(w.remaining-game.pulse.sent-game.pulse.credit)/3600.0)
        progress.value=100*(1-left/maxf(total,1))
        var seconds=ceili(left*60)
        walk.text="%d:%02d left"%[seconds/60,seconds%60]
        return
    var road=pointed_road(get_viewport().get_mouse_position())
    if road>=0:
        var route=w.routes[road]
        marker.position=game.camera.unproject_position(game.ground(Vector2(route[0],route[1])))-Vector2(97,48)
        marker.text="Walk to "+w.places[road]+"   ·   %d min"%route[2]
        marker.visible=true
        return
    # Only name an actor the player can see locally and is pointing at.
    var best=40.0
    for id in w.nearby:
        var head=game.agents[id].position+Vector3.UP*1.6
        if game.camera.is_position_behind(head):continue
        var pos=game.camera.unproject_position(head)
        var dist=pos.distance_to(get_viewport().get_mouse_position())
        if dist<best:
            best=dist
            nearby.text=game.who(id)+"   ·   Click to interact"
            nearby.position=pos-Vector2(115,54)
            nearby.visible=true

func pointed_road(screen):
    var best=52.0
    var road=-1
    for i in game.world.routes.size():
        if i==origin:continue
        var r=game.world.routes[i]
        var point=game.ground(Vector2(r[0],r[1]))
        if game.camera.is_position_behind(point):continue
        var distance=game.camera.unproject_position(point).distance_to(screen)
        if distance<best:
            best=distance
            road=i
    return road

func click_road(screen):
    var road=pointed_road(screen)
    if road<0:return
    destination.select(road)
    depart()
