from PIL import Image, ImageDraw, ImageFont
import os
RAIZ=os.path.join(os.path.dirname(__file__),'..')
def fonte(n,bold=False):
    p='/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf' if bold else '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
    return ImageFont.truetype(p,n) if os.path.exists(p) else ImageFont.load_default()
def quadro(passo=3):
    img=Image.new('RGB',(1200,675),(12,12,14)); d=ImageDraw.Draw(img,'RGBA')
    d.ellipse([820,-300,1360,240],fill=(58,36,24,140)); d.ellipse([-260,420,320,860],fill=(44,24,24,110))
    d.rounded_rectangle([60,44,420,84],20,outline=(127,29,29),width=2)
    d.text((82,53),'● local e privado · 127.0.0.1:2860',font=fonte(19),fill=(252,165,165))
    d.text((60,100),'Crises & Solidariedade',font=fonte(56,True),fill=(243,244,246))
    d.text((62,168),'pedidos urgentes × ofertas da comunidade',font=fonte(24),fill=(182,185,192))
    kpis=[('82%','cobertura',(248,113,113)),('4','pedidos',(251,191,36)),('39','unidades atendidas',(243,244,246)),('2','pendentes',(248,113,113))]
    for i,(v,r,cor) in enumerate(kpis):
        x=60+i*275; d.rounded_rectangle([x,215,x+255,345],24,fill=(255,255,255,13),outline=(255,255,255,32),width=2)
        d.text((x+24,232),v,font=fonte(58,True),fill=cor); d.text((x+26,305),r,font=fonte(19),fill=(156,163,175))
    d.rounded_rectangle([60,370,720,625],24,fill=(255,255,255,13),outline=(255,255,255,32),width=2)
    d.text((92,392),'Alocações — urgência primeiro',font=fonte(26,True),fill=(243,244,246))
    linhas=[('água ×24','Centro → Vila Rio',(239,68,68)),('abrigo ×5','Vila Rio → Vila Rio',(239,68,68)),('alimento ×10','Alto da Serra → Alto da Serra',(245,158,11))]
    for i,(a,b,cor) in enumerate(linhas[:passo]):
        y=442+i*56; d.rectangle([92,y,98,y+40],fill=cor)
        d.text((118,y-4),a,font=fonte(24,True),fill=(229,231,235)); d.text((330,y),b,font=fonte(20),fill=(182,185,192))
    d.rounded_rectangle([750,370,1140,625],24,fill=(255,255,255,13),outline=(255,255,255,32),width=2)
    d.text((782,392),'Rotas fictícias',font=fonte(26,True),fill=(243,244,246))
    pts=[(810,540),(945,455),(1080,535)]
    for i in range(passo-1):
        for t in range(0,101,8):
            x=pts[i][0]+(pts[i+1][0]-pts[i][0])*t//100; y=pts[i][1]+(pts[i+1][1]-pts[i][1])*t//100-28*(1-abs(t-50)/50)
            d.ellipse([x-3,y-3,x+3,y+3],fill=(248,113,113))
    for (x,y),cor in zip(pts,[(245,158,11),(239,68,68),(251,191,36)]): d.ellipse([x-10,y-10,x+10,y+10],fill=cor)
    d.text((782,575),'simulação local, sem mapa real',font=fonte(18),fill=(156,163,175))
    return img
os.makedirs(os.path.join(RAIZ,'assets'),exist_ok=True)
quadro().save(os.path.join(RAIZ,'assets','print.png'))
frames=[quadro(i) for i in (1,2,3,3)]
frames[0].save(os.path.join(RAIZ,'assets','demo.gif'),save_all=True,append_images=frames[1:],duration=[650,650,1400,500],loop=0)
print('assets gerados')
