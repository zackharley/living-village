extends RefCounted

# One real step is 1/60 s. At 12x it earns 12 units of village time.
# One unit is 1/60 village second. Keep real frame residue across rate changes.
const MINUTE=3600
var residue=0.0
var credit=0
var sent=0
var thread=Thread.new()
var command=""
var next_command=""

func accrue(dt,scale):
    if scale<=0:return
    residue+=dt*60.0
    var steps=floori(residue+1e-8)
    residue-=steps
    credit+=steps*scale

func pending():
    return thread.is_started()

func locked():
    return command!="" or next_command!=""

func due(world,scale):
    if next_command!="":return true
    if credit<=0:return false
    return scale==0 or credit>=scale*15 or credit+world.phase>=MINUTE or (world.remaining!=null and credit>=world.remaining)

# Worker code owns the pipe until join. Never touch a scene node here.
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

static func batch(io,units,action):
    var reply
    if units>0:
        reply=exchange(io,"0 pulse %d"%units)
        if not reply is Dictionary or not reply.ok:return null
    if action!="":reply=exchange(io,"0 "+action)
    return reply

func submit(io):
    sent=credit
    credit=0
    command=next_command
    next_command=""
    return thread.start(batch.bind(io,sent,command))==OK

func collect():
    var reply=thread.wait_to_finish()
    sent=0
    command=""
    return reply
