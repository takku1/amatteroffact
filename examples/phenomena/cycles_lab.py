"""Background Blender worker. Reads prepared arrays only."""

import json
import sys
from pathlib import Path
from math import radians, cos, sin
from types import SimpleNamespace

import bpy
import numpy as np
from mathutils import Vector

opt = SimpleNamespace(**json.loads(Path(sys.argv[-1]).read_text()))
job = opt.job
folder = Path(job["folder"])
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
if not opt.cpu:
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "OPTIX"
    prefs.refresh_devices()
    if any(d.type == "OPTIX" for d in prefs.devices):
        for d in prefs.devices:
            d.use = d.type == "OPTIX"
        scene.cycles.device = "GPU"
scene.cycles.samples = opt.samples
scene.cycles.max_bounces = 12
scene.cycles.transmission_bounces = 10
scene.cycles.use_denoising = True
scene.render.use_persistent_data = True
scene.render.resolution_x, scene.render.resolution_y = opt.width, opt.height
scene.render.resolution_percentage = 100
scene.render.image_settings.file_format = "PNG"
scene.view_settings.view_transform = "AgX"
scene.world = bpy.data.worlds.new("Studio")
scene.world.color = (0.32, 0.36, 0.44)
bounds = np.asarray(opt.bounds)
center = Vector(bounds * 0.5)
scale = float(max(bounds)) / 2


def aim(obj):
    obj.rotation_euler = (center - obj.location).to_track_quat("-Z", "Y").to_euler()


a, e, dist = opt.camera
a, e = radians(a), radians(e)
bpy.ops.object.camera_add(
    location=center + dist * Vector((sin(a) * cos(e), -cos(a) * cos(e), sin(e)))
)
cam = scene.camera = bpy.context.object
cam.data.lens = 40
cam.data.clip_start, cam.data.clip_end = opt.clip
aim(cam)
for offset, power, width, height, tint in [
    ((-3, -2, 4), 400, 3, 0.7, (1, 0.93, 0.83)),
    ((1, 2, 3), 580, 2, 1, (0.78, 0.91, 1)),
    ((3, -1, 1), 170, 0.38, 2.4, (1, 1, 1)),
]:
    bpy.ops.object.light_add(type="AREA", location=center + scale * Vector(offset))
    lamp = bpy.context.object
    lamp.data.energy = power * scale**2
    lamp.data.color = tint
    lamp.data.shape = "RECTANGLE"
    lamp.data.size, lamp.data.size_y = width * scale, height * scale
    aim(lamp)


def material(name, color, rough=0.45, ior=1.5, trans=0, scatter=0, grain=0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    tree = mat.node_tree
    bs = tree.nodes.get("Principled BSDF")
    bs.inputs["Base Color"].default_value = (*color, 1)
    bs.inputs["Roughness"].default_value = rough
    bs.inputs["IOR"].default_value = ior
    bs.inputs["Transmission Weight"].default_value = trans
    if trans:
        absorb = tree.nodes.new("ShaderNodeVolumeAbsorption")
        absorb.inputs["Color"].default_value = (0.32, 0.92, 0.975, 1)
        absorb.inputs["Density"].default_value = 0.62
        vol = tree.nodes.new("ShaderNodeVolumeScatter")
        vol.inputs["Density"].default_value = scatter
        add = tree.nodes.new("ShaderNodeAddShader")
        tree.links.new(absorb.outputs[0], add.inputs[0])
        tree.links.new(vol.outputs[0], add.inputs[1])
        tree.links.new(
            add.outputs[0], tree.nodes.get("Material Output").inputs["Volume"]
        )
    if grain:
        tex = tree.nodes.new("ShaderNodeTexNoise")
        tex.inputs["Scale"].default_value = grain
        tex.inputs["Detail"].default_value = 5
        coord = tree.nodes.new("ShaderNodeTexCoord")
        tree.links.new(coord.outputs["Object"], tex.inputs["Vector"])
        ramp = tree.nodes.new("ShaderNodeValToRGB")
        for item, k in zip(ramp.color_ramp.elements, (0.32, 1.45)):
            item.color = (*[min(1, c * k) for c in color], 1)
        tree.links.new(tex.outputs[0], ramp.inputs[0])
        tree.links.new(ramp.outputs[0], bs.inputs["Base Color"])
        bump = tree.nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = 0.36
        bump.inputs["Distance"].default_value = 0.002
        tree.links.new(tex.outputs[0], bump.inputs["Height"])
        tree.links.new(bump.outputs[0], bs.inputs["Normal"])
    return mat


ice = material("Ice", (0.97, 0.995, 1), 0.14, 1.31, 0.92, 0.65)
ice.node_tree.nodes["Principled BSDF"].inputs["Subsurface Weight"].default_value = 0.05
stone = material("Rock", (0.23, 0.205, 0.185), 0.8, 1.55, grain=24)
media = {
    -1: ice,
    0: stone,
    1: material("Sand", (0.63, 0.41, 0.18), 0.82, 1.54, grain=460),
    2: material("Mud", (0.14, 0.07, 0.035), 0.43, grain=60),
    3: material("Silicate", (0.11, 0.07, 0.06), 0.38),
    4: material("Water", (1, 1, 1), 0.018, 1.333, 1, 0.012),
    5: material("Snow", (0.91, 0.94, 0.97), 0.8, 1.31, grain=240),
    6: stone,
}
dark = material("Graphite", (0.035, 0.055, 0.075), 0.29)
steel = material("Steel", (0.36, 0.43, 0.48), 0.28)
steel.node_tree.nodes["Principled BSDF"].inputs["Metallic"].default_value = 0.8
blue = material("Markers", (0.012, 0.33, 0.59))
red = material("Escape", (1, 0.025, 0.004))
palette = [
    material(str(i), c)
    for i, c in enumerate(
        [
            (0.15, 0.11, 0.08),
            (0.95, 0.62, 0.08),
            (0.33, 0.12, 0.02),
            (0.95, 0.18, 0.015),
            (0.01, 0.34, 0.87),
            (0.86, 0.87, 0.9),
            (0.19, 0.17, 0.15),
            (0.23, 0.85, 0.98),
        ]
    )
]
gradient = [
    material(
        "Scale",
        tuple(
            np.interp(i, [0, 8, 16], chan)
            for chan in ((0.03, 0.02, 1), (0.055, 0.6, 0.75), (0.35, 0.42, 0.02))
        ),
    )
    for i in range(17)
]
missing = material("Unavailable", (0.46, 0.46, 0.46))


def box(pos, size, mat):
    bpy.ops.mesh.primitive_cube_add(size=1, location=pos)
    obj = bpy.context.object
    obj.dimensions = size
    obj.data.materials.append(mat)
    return obj


x, y, z = bounds
box(
    (0, 0, -0.21 * scale),
    (100 * scale, 100 * scale, 0.1 * scale),
    material("Studio floor", (0.16, 0.18, 0.2)),
)
box(
    (x / 2, y / 2, -0.11 * scale),
    (x + 0.16 * scale, y + 0.16 * scale, 0.1 * scale),
    dark,
)
box(
    (x / 2, y / 2, -0.056 * scale),
    (x + 0.12 * scale, y + 0.12 * scale, 0.008 * scale),
    material("Reference plate", (0.55, 0.59, 0.6)),
)
# Open measurement cage. Leave room below z=0 for inspecting leaks.
for k in range(3):
    for i, j in np.ndindex(2, 2):
        pos = np.zeros(3)
        pos[k], pos[(k + 1) % 3], pos[(k + 2) % 3] = 0.5, i, j
        size = np.full(3, 0.005 * scale)
        size[k] = bounds[k]
        box(pos * bounds, size, steel)
for i in np.arange(0, x + 0.00001, opt.cell):
    box(
        (i, -0.028 * scale, -0.051 * scale),
        (0.003 * scale, 0.038 * scale, 0.001 * scale),
        dark,
    )
if opt.mode == "grid":
    for k in range(3):
        u, v = (k + 1) % 3, (k + 2) % 3
        for i in np.arange(0, bounds[u] + 0.00001, opt.cell):
            for j in np.arange(0, bounds[v] + 0.00001, opt.cell):
                pos, size = np.zeros(3), np.full(3, 0.001 * scale)
                pos[k], pos[u], pos[v], size[k] = bounds[k] / 2, i, j, bounds[k]
                box(pos, size, steel)

bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=1)
unit = bpy.context.object
sphere = np.array([v.co[:] for v in unit.data.vertices])
tri = np.array([p.vertices[:] for p in unit.data.polygons])
bpy.data.objects.remove(unit, do_unlink=True)


def geometry(vertices, faces, mats):
    mesh = bpy.data.meshes.new("Frame")
    mesh.from_pydata(vertices.tolist(), [], faces.tolist())
    mesh.update()
    for mat in mats:
        mesh.materials.append(mat)
    mesh.polygons.foreach_set("use_smooth", np.ones(len(faces), bool))
    obj = bpy.data.objects.new("Sample", mesh)
    scene.collection.objects.link(obj)
    return obj


def markers(p, indices, mats, radius):
    if not len(p):
        return None
    v = (p[:, None, :] + sphere[None, :, :] * radius).reshape(-1, 3)
    f = (tri[None, :, :] + len(sphere) * np.arange(len(p))[:, None, None]).reshape(
        -1, 3
    )
    obj = geometry(v, f, mats)
    obj.data.polygons.foreach_set(
        "material_index", np.repeat(indices, len(tri)).astype(np.int32)
    )
    return obj


for j, step, time, outside in job["frames"]:
    objects = []
    with np.load(folder / f"{j}.npz") as data:
        p, m, bad = data["points"], data["material"], data["outside"]
        if opt.mode in ("matter", "wireframe"):
            for ident in np.unique(m):
                obj = geometry(
                    data[f"v{ident}"],
                    data[f"f{ident}"],
                    [media[ident] if opt.mode == "matter" else dark],
                )
                if opt.mode == "wireframe":
                    wire = obj.modifiers.new("Triangles", "WIREFRAME")
                    wire.thickness = 0.0008 * scale
                objects.append(obj)
        else:
            ids, mats = np.zeros(len(p), int), [blue]
            if opt.mode == "composition":
                ids, mats = m % 8, palette
            elif "values" in data:
                lo, hi = job["limits"]
                vals = data["values"]
                ids = np.where(
                    np.isfinite(vals),
                    np.rint(16 * (vals - lo) / max(hi - lo, 1e-20)),
                    17,
                )
                mats = gradient + [missing]
            objects.append(markers(p, ids, mats, opt.cell * 0.19))
        if outside:
            objects.append(
                markers(p[bad], np.zeros(outside, int), [red], opt.cell * 0.25)
            )
    scene.render.filepath = str(folder / f"{j}.png")
    bpy.ops.render.render(write_still=True)
    for obj in objects:
        mesh = obj.data
        bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.meshes.remove(mesh)
