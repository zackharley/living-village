"""Group complete triangles by horizontal position for Godot frustum culling."""
import struct
import numpy as np


def tiles(raw, skip):
    # The film includes the original workshop. Live play replaces that prefix.
    result = bytearray()
    cursor = 0
    while cursor < len(raw):
        count, = struct.unpack_from("<I", raw, cursor)
        cursor += 4
        data = np.frombuffer(raw, "<f4", 9 * count, cursor).reshape(3, -1, 3, 3)
        cursor += count * 36
        if skip:
            assert skip % 3 == 0 and skip <= count
            result.extend(struct.pack("<I", skip))
            result.extend(data[:, :skip // 3].tobytes())
            data = data[:, skip // 3:]
            skip = 0
        centers = data[0].mean(axis=1)
        cells = np.floor(centers[:, [0, 2]] / 10).astype(int)
        order = np.lexsort(cells.T)
        cuts = np.nonzero(np.any(np.diff(cells[order], axis=0), axis=1))[0] + 1
        for group in np.split(order, cuts):
            result.extend(struct.pack("<I", len(group) * 3))
            result.extend(data[:, group].tobytes())
    return result
