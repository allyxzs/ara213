#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (PIL) refletindo a UI real:
preto, vermelho neon pontual, fila de casos + balança de severidade."""
import math, os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
W, H = 1200, 750
BG, CARD, TXT, MUT, RED, AMB = (7,7,8), (22,22,26), (245,245,247), (154,160,171), (255,34,68), (255,176,32)

def fonte(tam, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, tam)
    return ImageFont.load_default()

CASOS = [("C-03 · participante-cinza","Segurança: dados de terceiros",75,"escalonar",RED),
         ("C-05 · participante-preto","Respeito nas conversas",62,"suspensao",(255,122,92)),
         ("C-02 · participante-verde","Sem spam repetido",41,"advertencia",AMB),
         ("C-06 · participante-amarelo","Sem spam repetido",25,"advertencia",AMB),
         ("C-04 · participante-rosa","Respeito nas conversas",24,"arquivar",(195,201,212)),
         ("C-01 · participante-azul","Spoilers no canal marcado",0,"arquivar",(195,201,212))]

def quadro(destaque=0, angulo=9):
    img = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(img, "RGBA")
    for i in range(300):  # brilho vermelho no canto
        d.ellipse([W-420+i, -320+i, W+180-i, 280-i], fill=(61,10,18,2))
    d.text((44,36), "ARA 213 · Moderação Justa", font=fonte(38,True), fill=TXT)
    d.text((44,88), "fila de casos · triagem explicável · decisão sempre humana", font=fonte(19), fill=MUT)
    for i,f in enumerate(["todas","arquivar","advertencia","suspensao","escalonar"]):
        x = 640+i*108
        d.rounded_rectangle([x,38,x+98,76],19, fill=RED if i==0 else (30,30,34), outline=(255,255,255,40))
        d.text((x+49,57), f, font=fonte(14,True), fill=TXT, anchor="mm")
    d.rounded_rectangle([44,128,520,706],24, fill=CARD, outline=(255,255,255,28))
    d.text((70,148), "Fila de casos", font=fonte(24,True), fill=TXT)
    for i,(nome,regra,pts,faixa,cor) in enumerate(CASOS):
        y = 196+i*84
        sel = i == destaque
        d.rounded_rectangle([66,y,498,y+72],16, fill=(14,14,16),
                            outline=RED if sel else (255,255,255,20), width=3 if sel else 1)
        d.text((84,y+12), nome, font=fonte(17,True), fill=TXT)
        d.text((84,y+40), regra, font=fonte(14), fill=MUT)
        d.text((478,y+14), str(pts), font=fonte(28,True), fill=cor, anchor="ra")
        d.rounded_rectangle([330,y+42,478,y+64],11, fill=cor+(38,))
        d.text((404,y+53), faixa, font=fonte(13,True), fill=cor, anchor="mm")
    d.rounded_rectangle([544,128,1156,706],24, fill=CARD, outline=(255,255,255,28))
    nome,regra,pts,faixa,cor = CASOS[destaque]
    d.text((574,150), nome, font=fonte(19), fill=MUT)
    d.text((570,182), str(pts), font=fonte(96,True), fill=TXT)
    d.text((700,246), "/ 100 pts", font=fonte(22), fill=MUT)
    # balança
    cx, cy, L = 900, 300, 210
    a = math.radians(angulo)
    ex, ey = cx-L*math.cos(a), cy-L*math.sin(a)
    dx, dy = cx+L*math.cos(a), cy+L*math.sin(a)
    d.line([cx,cy-40,cx,cy+170], fill=(138,143,153), width=8)
    d.polygon([(cx-52,cy+196),(cx+52,cy+196),(cx,cy+164)], fill=(42,42,46), outline=RED)
    d.line([ex,ey,dx,dy], fill=TXT, width=6)
    for px,py,c,rot in [(ex,ey,AMB,"contexto"),(dx,dy,RED,"severidade")]:
        d.line([px,py,px-34,py+58], fill=MUT, width=3); d.line([px,py,px+34,py+58], fill=MUT, width=3)
        d.pieslice([px-48,py+26,px+48,py+92], 0, 180, fill=(35,35,39), outline=c, width=3)
        d.text((px,py+44), rot, font=fonte(14,True), fill=c, anchor="mm")
    d.ellipse([cx-13,cy-13,cx+13,cy+13], fill=RED)
    d.rounded_rectangle([574,540,1126,600],14, fill=(255,34,68,22), outline=(255,34,68,110))
    d.text((592,552), "Ressalva: sugestão explicável — nenhuma sanção automática;", font=fonte(17), fill=(255,179,188))
    d.text((592,576), "a decisão final é sempre de uma pessoa moderadora.", font=fonte(17), fill=(255,179,188))
    d.text((574,622), f"faixa: {faixa} · prazo sugerido conforme a faixa", font=fonte(18,True), fill=cor)
    return img

os.makedirs(os.path.join(RAIZ,"assets"), exist_ok=True)
quadro(0, 9).save(os.path.join(RAIZ,"assets","print.png"))
quadros = [quadro(i, max(-14,min(14,(CASOS[i][2]-50)/50*14))) for i in range(6)]
quadros[0].save(os.path.join(RAIZ,"assets","demo.gif"), save_all=True,
                append_images=quadros[1:]+[quadros[0]], duration=900, loop=0)
print("print.png e demo.gif gerados")
