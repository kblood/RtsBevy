import struct,io,sys
from PIL import Image,ImageDraw,ImageFilter,ImageChops,ImageEnhance
src=Image.open(sys.argv[1]).convert('RGBA'); out=sys.argv[2]
def sheet(box):
    N=1024; im=Image.new('RGBA',(N,N),(0,0,0,0))
    mask=Image.new('L',(N,N),0); d=ImageDraw.Draw(mask); d.rounded_rectangle((20,20,N-21,N-21),190,fill=255)
    # The sea at dusk with a light in it, and pink salt round the edge.
    bg=Image.new('RGBA',(N,N),(38,30,74,255)); g=Image.new('L',(N,N),0); ImageDraw.Draw(g).ellipse((90,190,N-90,N+40),fill=255); g=g.filter(ImageFilter.GaussianBlur(120))
    bg=Image.composite(Image.new('RGBA',(N,N),(44,190,186,255)),bg,g)
    fig=src.crop(box).resize((N,N),Image.LANCZOS)
    r,gg,b,a=fig.split(); rgb=ImageEnhance.Brightness(Image.merge('RGB',(r,gg,b))).enhance(.95); fig=Image.merge('RGBA',(*rgb.split(),a))
    dark=Image.new('RGBA',(N,N),(18,14,40,255)); edge=a.filter(ImageFilter.MaxFilter(17)).filter(ImageFilter.GaussianBlur(3))
    bg.paste(dark,(0,0),edge); bg.alpha_composite(fig)
    im.paste(bg,(0,0),mask)
    ring=ImageDraw.Draw(im); ring.rounded_rectangle((20,20,N-21,N-21),190,outline=(22,16,44,255),width=40); ring.rounded_rectangle((44,44,N-45,N-45),168,outline=(255,158,186,255),width=18)
    return im
big=sheet((112,140,612,640)); small=sheet((255,168,535,448))
sizes=[16,20,24,32,40,48,64,128,256]
pics=[]
for s in sizes:
    im=(small if s<=24 else big).resize((s,s),Image.LANCZOS)
    if s<=48: im=im.filter(ImageFilter.UnsharpMask(.6,60,0))
    f=io.BytesIO(); im.save(f,'PNG'); 
    if s==256: data=f.getvalue()
    else:
        px=im.tobytes('raw','BGRA',0,-1); data=struct.pack('<IiiHHIIiiII',40,s,s*2,1,32,0,len(px),0,0,0,0)+px+bytes(((s+31)//32)*4*s)
    pics.append((s,data)); im.save(f'{out}/{s}.png')
b=struct.pack('<HHH',0,1,len(pics)); off=6+16*len(pics); body=b''
for s,d in pics: b+=struct.pack('<BBBBHHII',s%256,s%256,0,0,1,32,len(d),off+len(body)); body+=d
open(out+'/icon.ico','wb').write(b+body)
def res(kind,name,d):
    h=struct.pack('<HHHHIHHII',0xffff,kind,0xffff,name,0,0x1010,0,0,0); return struct.pack('<II',len(d),8+len(h))+h+d+bytes(-len(d)%4)
r=struct.pack('<II',0,32)+struct.pack('<HHHHIHHII',0xffff,0,0xffff,0,0,0,0,0,0)
grp=struct.pack('<HHH',0,1,len(pics))
for i,(s,d) in enumerate(pics,1): r+=res(3,i,d); grp+=struct.pack('<BBBBHHIH',s%256,s%256,0,0,1,32,len(d),i)
r+=res(14,1,grp); open(out+'/icon.res','wb').write(r)
show=Image.new('RGB',(620,280),(60,90,120)); x=10
for s in (256,128,64,48,32,16): show.paste(Image.open(f'{out}/{s}.png'),(x,10),Image.open(f'{out}/{s}.png')); x+=s+8
show.save(out+'/show.png')
