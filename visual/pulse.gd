extends RefCounted

# Worker code owns the pipe until completion. Never touch a scene node here.
static func exchange(io,line):
    io.store_line(line)
    io.flush()
    var size=io.get_32()
    if size<=0 or size>2000000:return null
    var bytes=io.get_buffer(size)
    while bytes.size()<size:
        var extra=io.get_buffer(size-bytes.size())
        if extra.is_empty():return null
        bytes.append_array(extra)
    return JSON.parse_string(bytes.get_string_from_utf8())

# One request in flight. The two semaphores transfer ownership of the
# request and reply without polling a shared variable from two threads.
var worker=Thread.new()
var wake=Semaphore.new()
var completed=Semaphore.new()
var pending=false
var request=""
var result

func run(io):
    while true:
        wake.wait()
        if request.is_empty():return
        result=exchange(io,request)
        completed.post()

func submit(io,line):
    assert(not pending)
    if not worker.is_started() and worker.start(run.bind(io))!=OK:return false
    pending=true
    request=line
    wake.post()
    return true

func receive(block):
    if not pending:return false
    if block:completed.wait()
    elif not completed.try_wait():return false
    pending=false
    return true

func shutdown():
    if not worker.is_started():return
    receive(true)
    request=""
    wake.post()
    worker.wait_to_finish()
