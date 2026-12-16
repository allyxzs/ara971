#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): tabela de azulejos
de laboratório com símbolos, estrelas de Pareto e frascos de score.
Nomes, scores e Pareto vêm da saída REAL de `./bin/ara971 demo`.
No GIF, os azulejos são revelados um a um."""
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
L, A = 820, 460
FD = "/usr/share/fonts/truetype/dejavu/"


def fonte(nome, tam):
    return ImageFont.truetype(FD + nome, tam)


SERIF_B = lambda t: fonte("DejaVuSerif-Bold.ttf", t)  # noqa: E731
SERIF = lambda t: fonte("DejaVuSerif.ttf", t)  # noqa: E731
MONO = lambda t: fonte("DejaVuSansMono.ttf", t)  # noqa: E731


def ler_demo():
    saida = subprocess.run([str(RAIZ / "bin" / "ara971"), "demo"],
                           capture_output=True, text=True, check=True, cwd=RAIZ).stdout
    itens = []
    for m in re.finditer(
            r"^\s*(\d+)\.\s+(.+?)\s+score ([\d,]+) \(faixa [\d,]+–[\d,]+, "
            r"incerteza ±(\d+)%\)( · PARETO)?", saida, re.M):
        itens.append({
            "pos": int(m.group(1)), "nome": m.group(2),
            "score": float(m.group(3).replace(",", ".")),
            "incerteza": m.group(4), "pareto": bool(m.group(5)),
        })
    if len(itens) != 10:
        sys.exit(f"demo inesperada: {len(itens)} candidatos parseados")
    return itens


def simbolo(nome):
    palavras = re.sub(r"[^A-Za-zÀ-ÿ ]", "", nome).split()
    if len(palavras) >= 2:
        return palavras[0][0].upper() + palavras[1][0].lower()
    return nome[:2]


def cena(itens, revelados=10):
    img = Image.new("RGB", (L, A), (223, 238, 234))
    d = ImageDraw.Draw(img, "RGBA")
    for x in range(0, L, 64):  # rejunte dos azulejos da parede
        d.line([(x, 0), (x, A)], fill=(20, 82, 74, 40), width=2)
    for y in range(0, A, 64):
        d.line([(0, y), (L, y)], fill=(20, 82, 74, 40), width=2)
    d.text((30, 20), "ARA 971 · Azulejos de Laboratório", font=SERIF_B(25), fill=(20, 82, 74))
    d.text((30, 54), "Materiais por IA — simulação rotulada, candidatos fictícios, sem IA de verdade",
           font=SERIF(13.5), fill=(61, 122, 110))
    # grade 5x2 de azulejos-amostra
    x0, y0, tam, esp = 34, 92, 140, 12
    for i, item in enumerate(itens[:revelados]):
        linha, coluna = divmod(i, 5)
        x = x0 + coluna * (tam + esp)
        y = y0 + linha * (tam + esp)
        fundo = (247, 221, 138) if item["pareto"] else (191, 230, 218)
        borda = (201, 151, 0) if item["pareto"] else (20, 82, 74)
        d.rectangle([x + 4, y + 5, x + tam + 4, y + tam + 5], fill=(18, 59, 52, 70))
        d.rectangle([x, y, x + tam, y + tam], fill=fundo, outline=borda, width=3)
        d.rectangle([x + 5, y + 5, x + tam - 5, y + tam - 5],
                    outline=(255, 255, 255, 160), width=2)
        d.text((x + 10, y + 8), str(item["pos"]), font=MONO(13), fill=(13, 47, 42))
        if item["pareto"]:
            d.text((x + tam - 24, y + 4), "★", font=SERIF_B(20), fill=(201, 151, 0))
        cor_simbolo = (122, 92, 0) if item["pareto"] else (20, 82, 74)
        d.text((x + tam / 2, y + 52), simbolo(item["nome"]), font=SERIF_B(40),
               fill=cor_simbolo, anchor="mm")
        nome = item["nome"]
        if len(nome) > 20:
            nome = nome[:19] + "…"
        d.text((x + tam / 2, y + 92), nome, font=SERIF(12.5), fill=(13, 47, 42), anchor="mm")
        d.text((x + tam / 2, y + 112), f"{item['score']:.4f} ±{item['incerteza']}%",
               font=MONO(12), fill=(13, 47, 42), anchor="mm")
        # frasco com o nível do score
        fx, fy = x + tam - 26, y + tam - 38
        d.rectangle([fx, fy, fx + 14, fy + 30], outline=(20, 82, 74), width=2, fill=(255, 255, 255))
        nivel = int(28 * item["score"])
        d.rectangle([fx + 2, fy + 30 - nivel, fx + 12, fy + 28], fill=(42, 157, 143))
    pareto = sum(1 for i in itens if i["pareto"])
    d.text((30, A - 30),
           f"★ fronteira de Pareto: {pareto} de 10 · 127.0.0.1:9710 · não é descoberta real",
           font=MONO(13), fill=(61, 122, 110))
    return img


def main():
    itens = ler_demo()
    cena(itens).save(RAIZ / "assets" / "print.png")
    quadros = [cena(itens, revelados=1 + i) for i in range(10)]
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets gerados: print.png e demo.gif (10 quadros)")


if __name__ == "__main__":
    main()
