import bpy, sys, math
from mathutils import Vector
# Usage: AIM="(0,-0.2,1.0)" DIST=4.2 YAW=5 blender -b --factory-startup --python draw.py -- assets/models/snapper.glb <picture>; then pack.py <picture> <folder>.
glb,out=sys.argv[sys.argv.index('--')+1:][:2]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=glb)
sc=bpy.context.scene
for o in bpy.data.objects: print('OBJ',o.name,o.type,o.parent.name if o.parent else '',[round(v,2) for v in o.dimensions])
for a in bpy.data.objects:
    if a.type=='ARMATURE':
        print('BONES',[(b.name,[round(v,2) for v in b.head_local]) for b in a.data.bones][:40])
        print('ACT',[x.name for x in bpy.data.actions][:20])
        idle=[x for x in bpy.data.actions if 'idle' in x.name.lower()]
        if a.animation_data and idle: a.animation_data.action=idle[0]; sc.frame_set(5)
for m in bpy.data.materials:
    print('MAT',m.name,[n.type for n in m.node_tree.nodes])
pts=[]
dg=bpy.context.evaluated_depsgraph_get()
for o in bpy.data.objects:
    if o.type=='MESH' and not o.hide_render:
        e=o.evaluated_get(dg); pts+=[e.matrix_world@Vector(c) for c in e.bound_box]
lo=[min(p[i] for p in pts) for i in range(3)]; hi=[max(p[i] for p in pts) for i in range(3)]
print('BOX',lo,hi)
h=hi[2]
cam=bpy.data.cameras.new('c'); co=bpy.data.objects.new('c',cam); sc.collection.objects.link(co); sc.camera=co
cam.type='PERSP'; cam.lens=70
import os
aim=Vector(eval(os.environ.get('AIM','(0,0,%f)'%(h*0.8)))); d=float(os.environ.get('DIST',h*1.6)); yaw=math.radians(float(os.environ.get('YAW','-25')))
co.location=aim+Vector((math.sin(yaw)*d,-math.cos(yaw)*d,d*0.12))
co.rotation_euler=(aim-co.location).to_track_quat('-Z','Y').to_euler()
def lamp(x,y,z,e,c,s):
    l=bpy.data.lights.new('l','AREA'); l.energy=e; l.color=c; l.size=s; o=bpy.data.objects.new('l',l); sc.collection.objects.link(o); o.location=aim+Vector((x,y,z)); o.rotation_euler=(aim-o.location).to_track_quat('-Z','Y').to_euler()
lamp(-2,-3,2.5,260,(1,.93,.82),1.5); lamp(2.5,1.5,1.5,420,(1,.45,.12),1); lamp(-2.5,2,1,260,(.35,.9,.7),1); lamp(0,-3,-1.5,60,(1,.6,.35),2)
w=bpy.data.worlds.new('w'); sc.world=w; w.color=(.25,.22,.3)
sc.render.engine='BLENDER_EEVEE' if 'BLENDER_EEVEE' in [i.identifier for i in bpy.types.RenderSettings.bl_rna.properties['engine'].enum_items] else 'BLENDER_EEVEE_NEXT'
sc.render.film_transparent=True; sc.view_settings.view_transform='Standard'
sc.render.resolution_x=sc.render.resolution_y=768
sc.render.filepath=out; sc.render.image_settings.file_format='PNG'; sc.render.image_settings.color_mode='RGBA'
bpy.ops.render.render(write_still=True)
