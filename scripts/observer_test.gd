extends SceneTree

func _initialize():
    exercise.call_deferred()

func exercise():
    var s=load("res://observer.tscn").instantiate()
    root.add_child(s)
    s.set_process(false)
    assert(s.world.seed=="7")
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
    assert(s.world.seconds==t and not s.thread.is_started())
    s.toggle_pause()
    s.inspector.show()
    s.details()
    assert(s.info.text.contains("Seed 7"))
    var actor=s.agents[1]
    actor.perform("eat","smith",1,1)
    assert(actor.loaf.visible)
    actor.perform("work","smith",1,1)
    assert(actor.mallet.visible and not actor.loaf.visible)
    print("Observer checks passed")
    quit()
