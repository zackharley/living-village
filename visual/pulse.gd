extends RefCounted

# Worker code owns the pipe until completion. Never touch a scene node here.
# A Unix pipe can split even the four-byte header. Wait for readable
# bytes before a blocking read so an empty or stalled peer cannot hang drain().
static func read_exact(io,count):
    var bytes=PackedByteArray()
    var deadline=Time.get_ticks_msec()+5000
    while bytes.size()<count:
        var available=io.get_length()
        if available>0:
            var chunk=io.get_buffer(mini(count-bytes.size(),available))
            if not chunk.is_empty():
                bytes.append_array(chunk)
                continue
        if Time.get_ticks_msec()>=deadline:return PackedByteArray()
        OS.delay_usec(250)
    return bytes

static func exchange(io,line):
    if not io.is_open():return "closed pipe"
    io.store_line(line)
    io.flush()
    if io.get_error()!=OK:return "could not send command"
    var header=read_exact(io,4)
    if header.size()!=4:return "missing reply header"
    var size=header.decode_u32(0)
    if size<=0 or size>8000000:return "invalid reply length"
    var bytes=read_exact(io,size)
    if bytes.size()!=size:return "interrupted reply"
    var frame=JSON.parse_string(bytes.get_string_from_utf8())
    if not frame is Dictionary or not frame.has("cast"):return "unreadable reply"
    return frame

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
