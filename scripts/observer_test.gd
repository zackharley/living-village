extends SceneTree

func _initialize():
    exercise.call_deferred()

func exercise():
    var s=load("res://observer.tscn").instantiate()
    root.add_child(s)
    s.set_process(false)
    assert(s.world.seed=="7")
    # Deliver three ticks together, then render twice without a reply.
    var player=s.agents[0]
    var origin=s.world.cast[0][1]
    var initial_phase=player.phase
    var stalls=0
    var largest=0.
    for frame in 120:
        if frame%3==0:s.world.cast[0][1]+=1.4*3/60.
        var prev=player.position.x
        s.draw_field(1./60)
        var dx=player.position.x-prev
        if dx<=0:stalls+=1
        largest=maxf(largest,dx)
        assert(absf(s.camera.position.distance_to(player.position+Vector3.UP*1.1)-s.distance)<.001)
    print("Walk stalls ",stalls," peak step ",largest," cycles ",(player.phase-initial_phase)/TAU)
    assert(stalls==0 and largest<.04)
    assert(player.phase-initial_phase>11.8)
    for frame in 30:s.draw_field(1./60)
    assert(absf(player.position.x-origin-2.8)<.001)
    assert(absf(player.phase-initial_phase-2.8*4.45)<.001)
    assert(absf(player.legs[0].rotation.x)<.001)
    s.world.cast[0][1]=origin
    s.draw_field(0)
    assert(absf(player.position.x-origin)<.001)
    var x=s.world.cast[0][1]
    s.toggle_actions()
    assert(s.menu_box.visible)
    s.commit()
    s.drain()
    assert(s.world.coins==6)
    s.exchange([30,0,1,false,"",0])
    s.send([300,1,0,false,"",0])
    s.drain()
    s.draw_field(0)
    assert(s.world.cast[0][1]>x+6.9)
    assert(s.agents[0].position.distance_to(s.camera.position)<9)
    var t=s.world.seconds
    s.toggle_pause()
    s._process(1)
    assert(s.world.seconds==t and not s.pipe.pending)
    assert(s.frozen and not s.keys.visible)
    s._process(1)
    assert(s.canvas.render_target_update_mode!=SubViewport.UPDATE_ALWAYS)
    s.toggle_pause()
    s._process(0)
    assert(not s.frozen and s.keys.visible and s.canvas.render_target_update_mode==SubViewport.UPDATE_ALWAYS)
    s.open_book(false)
    assert(s.history.text.contains("Thomas") and not s.history.text.contains("Trust"))
    s.open_book(true)
    assert(s.history.text.contains("Trust"))
    s.details()
    assert(s.info.text.contains("Seed 7"))
    var actor=s.agents[1]
    actor.perform("eat","smith",1,1)
    assert(actor.loaf.visible)
    actor.perform("work","smith",1,1)
    assert(actor.mallet.visible and not actor.loaf.visible)
    s.toggle_pause()
    s.toggle_pause()
    s.start_village("48","control")
    assert(s.world.seed=="48" and s.world.journal.is_empty())
    for cmd in [[30,0,1],[150,1,0],[130,0,-1]]:s.exchange(cmd+[false,"",0])
    var bought=false
    for offer in s.world.actions:
        if offer[0]=="bread":
            s.exchange([0,0,0,false,"bread",int(offer[1])])
            bought=true
            break
    assert(bought)
    s.open_book(true)
    assert(s.history.text.contains("You bought one loaf") and s.history.text.contains("forecast"))
    s.roster.select(3)
    s.details()
    assert(s.info.text.contains("Last decision"))
    s.toggle_pause()
    s.start_village("44","control")
    assert(s.world.cast[1][4]>0)
    s.start_village("44","audit-witness")
    assert(s.world.seed=="44" and s.world.cast[1][4]==0)
    s.open_book(true)
    s.roster.select(2)
    s.details()
    assert(s.info.text.contains("Safety"))
    s.start_village("7","public")
    assert(s.world.cast[2][10].contains("Food leads (10)"))
    assert(s.world.cast[2][10].contains("Hall filings 0"))
    s.start_village("7","hidden")
    assert(s.world.cast[2][10].contains("Food leads (0)"))
    s.start_village("7","village")
    assert(s.world.news.contains("Workshop"))
    s.exchange([0,0,0,false,"talk",1])
    assert(s.world.message.contains("Cottage"))
    s.start_village("44","aftermath")
    assert(s.world.cast[1][4]==0)
    s.start_village("53","village")
    assert(s.world.seed=="53" and s.world.news.contains("Workshop"))
    for seed in ["34","68","25","75"]:
        s.start_village(seed,"aftermath")
        assert(s.world.seed==seed and s.world.cast[1][4]==0)
    for seed in ["53","9"]:
        s.start_village(seed,"productive")
        assert(s.world.seed==seed and s.world.news.contains("Workshop"))
        s.exchange([0,0,0,false,"talk",1])
        assert(s.world.message.contains("workshop plane"))
    for scene in ["wages","fuel","skills","skills-fuel"]:
        s.start_village("53" if scene=="wages" else "7",scene)
        assert(s.world.cast[8][10].contains("primary shifts"))
        assert(s.world.has("practice")==scene.begins_with("skills"))
    var views={"town":"workshop","town2":"vacant","town4":"converting","town8":"bakery","town60":"bakery","town-rich":"workshop"}
    for scenario in views:
        s.start_village("7",scenario)
        assert(s.world.property==views[scenario] and not s.tool.visible)
        assert(s.shop.interiors[s.world.property].visible)
        assert(s.world.cast[2][10].contains("Intent"))
    s.start_village("53","town60")
    assert(s.world.cast[41][0]=="Alan 41" and s.world.cast[41][4]>0)
    assert(s.world.cast[41][10].contains("52 market jobs (lifetime)"))
    s.start_village("53","town-school")
    assert(s.world.cast[8][10].contains("0 lessons"))
    var opening=s.world.seconds
    s.start_village("53","town-teaching")
    assert(s.world.seconds-opening==60*86400)
    assert(s.world.cast.any(func(person):return person[10].contains("Last teacher")))
    s.start_village("3","town-teaching")
    assert(s.world.cast[44][10].contains("Baking 14") and s.world.cast[44][10].contains("4 lessons · Last teacher Rose 22"))
    for scene in ["firms","premium"]:
        s.start_village("7",scene)
        assert(s.world.bakery.contains("Workshop") and s.world.bakery.contains("wood bid"))
    for scene in ["orders","orders-fuel"]:
        s.start_village("7",scene)
        assert(s.world.bakery.contains("Bakery accounts"))
    for i in 20:
        s.send([1,0,0,false,"motion",0])
        s.drain()
        assert(not s.world.has("journal"))
    s.open_book(true)
    assert(s.world.has("journal") and s.info.text.contains("Seed 7"))
    s.toggle_pause()
    var event=InputEventKey.new()
    event.pressed=true
    event.keycode=KEY_F2
    s._unhandled_input(event)
    s.sample_at=Time.get_ticks_usec()-800000
    s.sample_frames()
    assert(s.meter.visible and s.meter.text.contains("FPS"))
    event.keycode=KEY_F4
    s._unhandled_input(event)
    assert(s.preset==1)
    for mode in [0,1,2,3,0]:
        s.preset=mode
        s.update_quality()
        assert(s.sun_light.shadow_enabled==(mode>=2))
        assert(root.content_scale_mode==(Window.CONTENT_SCALE_MODE_VIEWPORT if mode<2 else Window.CONTENT_SCALE_MODE_CANVAS_ITEMS))
        assert(s.canvas.get_camera_3d()==s.camera)
        if mode<2:assert(s.canvas.size==[Vector2i(640,360),Vector2i(960,540)][mode])
    s.send([1,0,0,false,"motion",0])
    s.drain()
    s.exchange([0,0,0,false,"",0])
    var saved=s.checkpoint
    assert(saved.length()>100)
    var drag=InputEventMouseMotion.new()
    drag.button_mask=MOUSE_BUTTON_MASK_LEFT
    drag.relative=Vector2(12,4)
    var yaw=s.yaw
    s._input(drag)
    assert(s.yaw!=yaw)
    s.toggle_pause()
    yaw=s.yaw
    s._input(drag)
    assert(s.yaw==yaw)
    s.toggle_pause()
    # Break a real worker connection and require the full saved state back.
    s.child.stdio.close()
    s.send([1,0,0,false,"motion",0])
    s.drain()
    assert(s.child.has("stdio") and s.feedback.text.contains("Reconnected"))
    assert(s.checkpoint==saved)
    s.send([10,0,0,false,"motion",0])
    s.drain()
    assert(not s.world.has("journal"))
    print("Observer checks passed")
    quit()
