#!/usr/bin/env python3
"""Gera logo.svg, print.png e demo.gif (PIL, offline, determinístico)."""
import os
from PIL import Image, ImageDraw, ImageFont
CFG = {'bg': '#07150a', 'card': '#0e2a14', 'acc': '#a6ff3d', 'acc2': '#3ddc84', 'txt': '#f2ffe6', 'mut': '#a9cfa0', 'onacc': '#0a2405', 'icone': '266', 'titulo': 'Hortas Comunitárias', 'sub': 'Plantio coletivo e colheita dividida · 127.0.0.1:2660', 'pilulas': ['Canteiros', 'Escala de rega', 'Colheita dividida', 'Alertas'], 'numeros': [('35 m²', 'de canteiros'), ('350 L', 'água/semana'), ('143 kg', 'colheita esperada'), ('6', 'canteiros ativos')], 'painel': 'Progresso do ciclo por canteiro', 'linhas': [('A1 alface', '80%', 0.8), ('A2 tomate', '65%', 0.65), ('B1 cenoura', '100%', 1.0), ('B2 couve', '36%', 0.36), ('C1 feijão-vagem', '67%', 0.67)], 'lateral': 'Rega & colheita', 'destaques': ['seg = Marina', 'ter = Rui', '⚠ B1 cenoura pronta', 'Marina → 51 kg']}
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def font(sz, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, sz)
    return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def blend(a,b,t): return tuple(int(a[i]+(b[i]-a[i])*t) for i in range(3))
def rr(d,box,r,fill=None,outline=None,width=1): d.rounded_rectangle(box,radius=r,fill=fill,outline=outline,width=width)
def frame(step=0, total=12):
    W,H=1200,760; bg,card,acc,acc2,txt,mut=[hx(CFG[k]) for k in ("bg","card","acc","acc2","txt","mut")]
    im=Image.new("RGB",(W,H),bg); d=ImageDraw.Draw(im,"RGBA")
    for y in range(H): d.line([(0,y),(W,y)],fill=blend(bg,card,y/H*0.55))
    d.ellipse([W-420,-260,W+180,340],fill=acc+(38,)); d.ellipse([-260,H-320,300,H+240],fill=acc2+(30,))
    # topo: logo + titulo + pilulas
    rr(d,[48,40,116,108],20,fill=acc); d.text((82,74),CFG["icone"],font=font(34,True),fill=hx(CFG["onacc"]),anchor="mm")
    d.text((136,52),CFG["titulo"],font=font(34,True),fill=txt)
    d.text((138,94),CFG["sub"],font=font(18),fill=mut)
    x=48
    for i,p in enumerate(CFG["pilulas"]):
        tw=d.textlength(p,font=font(17,True))+36
        sel=(i==step%len(CFG["pilulas"]))
        rr(d,[x,140,x+tw,186],23,fill=acc if sel else card,outline=None if sel else mut+(90,))
        d.text((x+tw/2,163),p,font=font(17,True),fill=hx(CFG["onacc"]) if sel else txt,anchor="mm"); x+=tw+14
    # numeros grandes
    cw=(W-96-3*18)/4
    for i,(n,lab) in enumerate(CFG["numeros"]):
        x0=48+i*(cw+18); rr(d,[x0,214,x0+cw,348],24,fill=card+(235,),outline=mut+(70,))
        d.rectangle([x0,214,x0+cw,222],fill=acc if i%2==0 else acc2)
        d.text((x0+24,238),n,font=font(52,True),fill=acc if i%2==0 else acc2)
        d.text((x0+24,306),lab,font=font(17),fill=mut)
    # painel principal: linhas com barras
    rr(d,[48,376,760,712],26,fill=card+(235,),outline=mut+(70,))
    d.text((76,398),CFG["painel"],font=font(23,True),fill=txt)
    prog=min(1.0,(step+1)/total)
    for i,(nome,val,frac) in enumerate(CFG["linhas"]):
        y=448+i*52
        d.text((76,y),nome,font=font(19),fill=txt)
        d.text((732,y),val,font=font(19,True),fill=acc,anchor="ra")
        rr(d,[76,y+28,732,y+40],6,fill=mut+(70,))
        rr(d,[76,y+28,76+656*frac*prog,y+40],6,fill=acc if i%2==0 else acc2)
    # painel lateral: destaques
    rr(d,[784,376,1152,712],26,fill=card+(235,),outline=mut+(70,))
    d.text((812,398),CFG["lateral"],font=font(23,True),fill=txt)
    for i,t in enumerate(CFG["destaques"]):
        y=448+i*64; rr(d,[812,y,1124,y+50],16,fill=bg+(200,),outline=acc+(120,) if i==step%len(CFG["destaques"]) else mut+(60,))
        d.ellipse([830,y+16,848,y+34],fill=acc if i%2==0 else acc2)
        d.text((862,y+25),t,font=font(18),fill=txt,anchor="lm")
    return im
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    logo="<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 120 120\"><rect width=\"120\" height=\"120\" rx=\"28\" fill=\""+CFG["acc"]+"\"/><text x=\"60\" y=\"76\" font-family=\"sans-serif\" font-size=\"52\" font-weight=\"bold\" text-anchor=\"middle\" fill=\""+CFG["onacc"]+"\">"+CFG["icone"]+"</text></svg>\n"
    open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
    frame(5).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=260,loop=0)
    print("assets gerados: logo.svg print.png demo.gif")
if __name__=="__main__": main()
