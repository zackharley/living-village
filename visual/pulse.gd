extends RefCounted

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
