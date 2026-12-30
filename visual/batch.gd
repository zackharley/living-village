extends RefCounted

# Bake only rigid siblings. Keep joints, doors and held props independent.
static var painted:StandardMaterial3D
static func combine(parent:Node3D,keep:Array=[]):
    var vertices=PackedVector3Array()
    var normals=PackedVector3Array()
    var colors=PackedColorArray()
    var indices=PackedInt32Array()
    for part in parent.get_children():
        if not part is MeshInstance3D or part in keep:continue
        var arrays=part.mesh.surface_get_arrays(0)
        var offset=vertices.size()
        var normal_basis=part.basis.inverse().transposed()
        var paint=part.material_override.albedo_color
        for index in arrays[Mesh.ARRAY_INDEX]:indices.append(index+offset)
        for point in arrays[Mesh.ARRAY_VERTEX]:
            vertices.append(part.transform*point)
            colors.append(paint)
        for normal in arrays[Mesh.ARRAY_NORMAL]:
            normals.append((normal_basis*normal).normalized())
        part.free()
    if vertices.is_empty():return
    if painted==null:
        painted=StandardMaterial3D.new()
        painted.vertex_color_use_as_albedo=true
        painted.vertex_color_is_srgb=true
        painted.roughness=.93
    var surface=[]
    surface.resize(Mesh.ARRAY_MAX)
    surface[Mesh.ARRAY_VERTEX]=vertices
    surface[Mesh.ARRAY_NORMAL]=normals
    surface[Mesh.ARRAY_COLOR]=colors
    surface[Mesh.ARRAY_INDEX]=indices
    var batch=MeshInstance3D.new()
    batch.mesh=ArrayMesh.new()
    batch.mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,surface)
    batch.material_override=painted
    parent.add_child(batch)
