#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 540 com PIL.

Cena: jornal impresso dobrado sobre a mesa — cabeçalho, manchete real do
briefing demo, colunas e dobra central. No GIF, o carimbo "SEM RUÍDO"
desce girando e o sublinhado da manchete cresce.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF_R = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"


def f(caminho, tam):
    return ImageFont.truetype(caminho, tam)


def cena(quadro=0):
    img = Image.new("RGB", (820, 460), (61, 56, 48))
    d = ImageDraw.Draw(img, "RGBA")
    for i in range(460):
        d.line([(0, i), (820, i)], fill=(72 - i // 30, 66 - i // 30, 56 - i // 34))
    # folha do jornal
    d.rectangle([70, 26, 750, 434], fill=(247, 241, 222))
    d.rectangle([70, 26, 750, 434], outline=(190, 175, 140), width=2)
    # dobra central
    for x in range(382, 438):
        alpha = int(46 * (1 - abs(x - 410) / 28))
        d.line([(x, 26), (x, 434)], fill=(60, 50, 30, max(alpha, 0)))
    d.text((96, 42), "ARA 540", font=f(SERIF_R, 13), fill=(90, 83, 68))
    edicao = "EDIÇÃO LOCAL · 127.0.0.1:5400"
    d.text((724 - d.textlength(edicao, font=f(SERIF_R, 13)), 42), edicao, font=f(SERIF_R, 13), fill=(90, 83, 68))
    titulo = "O Briefing Sem Ruído"
    d.text((410 - d.textlength(titulo, font=f(SERIF, 44)) / 2, 62), titulo,
           font=f(SERIF, 44), fill=(29, 26, 20))
    d.line([(96, 124), (724, 124)], fill=(29, 26, 20), width=4)
    d.line([(96, 131), (724, 131)], fill=(29, 26, 20), width=1)
    d.text((96, 142), "MANCHETE · CIDADE · JORNAL DA CIDADE · 9,4 PTS",
           font=f(SERIF, 13), fill=(140, 47, 27))
    manchete = ["Prefeitura anuncia novo parque",
                "linear às margens do rio"]
    for i, linha in enumerate(manchete):
        d.text((96, 164 + 36 * i), linha, font=f(SERIF, 30), fill=(29, 26, 20))
    # sublinhado crescendo
    largura = min(560, 60 + 52 * quadro)
    d.line([(96, 240), (96 + largura, 240)], fill=(140, 47, 27), width=4)
    # colunas de texto (linhas) + matérias reais
    materias = [("Safra de café deve crescer 8%", "ECONOMIA · 7,2 PTS"),
                ("Nascentes mapeadas na bacia", "MEIO AMBIENTE · 4,7 PTS"),
                ("Biblioteca abre aos sábados", "CULTURA · 5,2 PTS"),
                ("Time da casa assume a liderança", "ESPORTE · 3,1 PTS")]
    for i, (tit, meta) in enumerate(materias):
        x = 96 if i % 2 == 0 else 438
        y = 262 + 82 * (i // 2)
        d.text((x, y), meta, font=f(SERIF, 11), fill=(140, 47, 27))
        d.text((x, y + 16), tit, font=f(SERIF, 16), fill=(29, 26, 20))
        for j in range(3):
            d.line([(x, y + 46 + 12 * j), (x + 262 - (30 if j == 2 else 0), y + 46 + 12 * j)],
                   fill=(150, 140, 115), width=4)
    # carimbo descendo/girando
    progresso = min(quadro, 8) / 8
    cy = int(60 + 302 * progresso)
    carimbo = Image.new("RGBA", (210, 64), (0, 0, 0, 0))
    dc = ImageDraw.Draw(carimbo)
    dc.rounded_rectangle([4, 4, 206, 60], 8, outline=(140, 47, 27, 230), width=4)
    dc.text((22, 16), "SEM RUÍDO ✓", font=f(SERIF, 27), fill=(140, 47, 27, 230))
    carimbo = carimbo.rotate(14 - 22 * progresso, expand=True, resample=Image.BICUBIC)
    img.paste(carimbo, (560, cy), carimbo)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(11).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=220, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
