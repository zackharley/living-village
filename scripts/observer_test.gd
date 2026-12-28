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
    print("Observer checks passed")
    quit()
