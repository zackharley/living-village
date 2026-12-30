extends SceneTree

func _initialize():
    measure.call_deferred()

func measure():
    var start=Time.get_ticks_usec()
    var s=load("res://observer.tscn").instantiate()
    root.add_child(s)
    s.set_process(false)
    for arg in OS.get_cmdline_user_args():
        if arg.begins_with("preset="):
            s.preset=clampi(int(arg.get_slice("=",1)),0,3)
            s.update_quality()
    s.draw_field(0)
    print("ready ms ",(Time.get_ticks_usec()-start)/1000.)
    var render=DisplayServer.get_name()!="headless"
    for i in 5:await process_frame
    start=Time.get_ticks_usec()
    var verb="" if "baseline" in OS.get_cmdline_user_args() else "motion"
    for i in 100:
        s.exchange([1,0,0,false,verb,0])
    print("exchange us ",(Time.get_ticks_usec()-start)/100.)
    for angle in [.12,1.69,3.26]:
        s.yaw=angle
        s.draw_field(0)
        for i in 4:await process_frame
        var cpu=0
        start=Time.get_ticks_usec()
        var count=12 if render else 300
        for i in count:
            var t=Time.get_ticks_usec()
            s.scene_time+=1./60
            s.draw_field(1./60)
            cpu+=Time.get_ticks_usec()-t
            if render:await process_frame
        print("yaw ",angle," draw_field us ",float(cpu)/count," frame ms ",(Time.get_ticks_usec()-start)/1000./count," calls ",Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)," primitives ",Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME))
    s.toggle_pause()
    s._process(0)
    for i in 5:await process_frame
    start=Time.get_ticks_usec()
    var frames=24 if render else 300
    for i in frames:
        s._process(1./60)
        if render:await process_frame
    print("paused ms ",(Time.get_ticks_usec()-start)/1000./frames," calls ",Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)," size ",root.size)
    if render and "capture" in OS.get_cmdline_user_args():root.get_texture().get_image().save_png("/tmp/observer.png")
    quit()
