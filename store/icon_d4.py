"""Rust Dock icon D4 (copied from RustDock/tools/icons-dock.py): builds `icon`, 1024 px RGBA."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
S=1024
def U(v): return v*S/256
def mask(fn):
    m=Image.new("L",(S,S),0); fn(ImageDraw.Draw(m)); return m
def rr(box,r): return mask(lambda d:d.rounded_rectangle(tuple(U(v) for v in box),U(r),fill=255))
def ell(box): return mask(lambda d:d.ellipse(tuple(U(v) for v in box),fill=255))
def grad(c1,c2,vert=False):
    y,x=np.mgrid[0:S,0:S]/(S-1); t=y if vert else (x*0.4+y*0.6)
    c1,c2=np.array(c1,float),np.array(c2,float)
    return c1*(1-t[...,None])+c2*t[...,None]
BL=((96,205,255),(0,103,192))   # Windows light blue -> blue
def layer(m,cols=BL,alpha=1.0,vert=False,gloss=0.35):
    rgb=grad(*cols,vert=vert)
    a=np.asarray(m,float)/255*alpha
    img=np.dstack([rgb,a*255]).astype(np.uint8)
    im=Image.fromarray(img,"RGBA")
    # glass: top highlight inside the shape
    bb=m.getbbox()
    if bb and gloss:
        hl=Image.new("L",(S,S),0); d=ImageDraw.Draw(hl)
        h=(bb[3]-bb[1]); d.rectangle((bb[0],bb[1],bb[2],bb[1]+h*0.45),fill=int(255*gloss))
        hl=hl.filter(ImageFilter.GaussianBlur(h*0.12))
        hl=Image.fromarray((np.asarray(hl,float)*np.asarray(m,float)/255*alpha).astype(np.uint8))
        white=Image.new("RGBA",(S,S),(255,255,255,0)); white.putalpha(hl)
        im=Image.alpha_composite(im,white)
    # thin light rim
    er=m.filter(ImageFilter.MinFilter(int(U(2.4))|1))
    rim=Image.fromarray(np.clip(np.asarray(m,float)-np.asarray(er,float),0,255).astype(np.uint8))
    rim=Image.fromarray((np.asarray(rim,float)*0.45*alpha).astype(np.uint8))
    w=Image.new("RGBA",(S,S),(255,255,255,0)); w.putalpha(rim)
    return Image.alpha_composite(im,w)
def shadow(m,k=0.35,dy=6,blur=8):
    sh=Image.new("L",(S,S),0); sh.paste(m,(0,int(U(dy))))
    sh=sh.filter(ImageFilter.GaussianBlur(U(blur)))
    s=Image.new("RGBA",(S,S),(0,20,50,0)); s.putalpha(Image.fromarray((np.asarray(sh,float)*k).astype(np.uint8))); return s
def stack(*ls):
    im=Image.new("RGBA",(S,S),(0,0,0,0))
    for l in ls: im=Image.alpha_composite(im,l)
    return im
def union(*ms):
    a=np.max([np.asarray(m) for m in ms],axis=0); return Image.fromarray(a)
def minus(a,b): return Image.fromarray(np.clip(np.asarray(a,int)-np.asarray(b,int),0,255).astype(np.uint8))

def flu(m,c1,c2,alpha=1.0):
    # Windows 11 Fluent: soft diagonal gradient, no gloss
    rgb=grad(c1,c2); a=np.asarray(m,float)/255*alpha
    return Image.fromarray(np.dstack([rgb,a*255]).astype(np.uint8),"RGBA")
def soft(m,k=0.28,dy=4,blur=6): return shadow(m,k,dy,blur)
D=((40,153,245),(15,108,189)); L=((120,212,255),(40,153,245)); P=((235,246,255),(190,225,250)); A=((96,205,255),(0,120,212))

W1=((255,255,255),(214,236,255))
T=[(52+i*58,164,92+i*58,202) for i in range(3)]
bp=rr((36,20,220,188),34); fb=rr((16,150,240,216),28)
icon=stack(soft(bp,0.18),flu(bp,(150,215,255),(70,170,240),alpha=0.6),soft(fb),flu(fb,*D),
           flu(rr(T[0],10),*W1),flu(rr(T[1],10),(150,225,255),(96,205,255)),flu(rr(T[2],10),*W1))
