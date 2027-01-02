"""Hace los dibujos de las fichas del Mahjong que son nuestros: círculos, bambúes, dragón blanco, flores y estaciones.

Los caracteres, los vientos y los otros dos dragones son de FluffyStuff (CC0); aquí solo se les ponen nuestras tintas.
Uso: python herramientas/fichas.py   (escribe en app/recursos/mahjong)
"""
import math
import random
import re
from pathlib import Path

AQUI = Path(__file__).resolve().parent.parent / "app" / "recursos" / "mahjong"
TINTA, AZUL, VERDE, ROJO = "#1c1f2b", "#1d4e9e", "#14713f", "#c2272d"
HUECO = "#fdf6e4"


def f(n):
    return f"{n:.1f}".rstrip("0").rstrip(".")


def hoja(dentro, defs=""):
    d = f"<defs>{defs}</defs>" if defs else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400" width="300" height="400">{d}{dentro}</svg>\n'


def escribe(nombre, svg):
    (AQUI / f"{nombre}.svg").write_text(svg, encoding="utf-8", newline="\n")


def gira(x, y, g):
    return x * math.cos(g) - y * math.sin(g), x * math.sin(g) + y * math.cos(g)


# ---- Círculos ----

def moneda(x, y, r, color):
    """Un aro con una flor de cuatro pétalos calada, como las monedas antiguas."""
    s = f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(r)}" fill="{color}"/>'
    s += f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(r * .79)}" fill="none" stroke="{HUECO}" stroke-width="{f(r * .11)}"/>'
    for i in range(4):
        g = math.pi / 4 + i * math.pi / 2
        px, py = x + math.cos(g) * r * .37, y + math.sin(g) * r * .37
        s += (f'<ellipse cx="{f(px)}" cy="{f(py)}" rx="{f(r * .255)}" ry="{f(r * .135)}" '
              f'transform="rotate({f(math.degrees(g))} {f(px)} {f(py)})" fill="{HUECO}"/>')
    return s + f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(r * .10)}" fill="{HUECO}"/>'


def circulo_uno():
    x, y = 150, 200
    s = f'<circle cx="{x}" cy="{y}" r="122" fill="{VERDE}"/><circle cx="{x}" cy="{y}" r="109" fill="{HUECO}"/>'
    for i in range(24):
        g = i * math.tau / 24
        px, py = x + math.cos(g) * 92, y + math.sin(g) * 92
        s += f'<circle cx="{f(px)}" cy="{f(py)}" r="9.2" fill="{TINTA if i % 2 else AZUL}"/>'
    s += f'<circle cx="{x}" cy="{y}" r="74" fill="{AZUL}"/><circle cx="{x}" cy="{y}" r="65" fill="{HUECO}"/>'
    for i in range(12):
        g = i * math.tau / 12
        px, py = x + math.cos(g) * 43, y + math.sin(g) * 43
        s += (f'<ellipse cx="{f(px)}" cy="{f(py)}" rx="20" ry="9.5" '
              f'transform="rotate({f(math.degrees(g))} {f(px)} {f(py)})" fill="{ROJO}"/>')
    return s + f'<circle cx="{x}" cy="{y}" r="21" fill="{ROJO}"/><circle cx="{x}" cy="{y}" r="11" fill="{HUECO}"/>'


CIRCULOS = {
    2: (66, [(150, 108, VERDE), (150, 292, AZUL)]),
    3: (57, [(76, 92, AZUL), (150, 200, ROJO), (224, 308, VERDE)]),
    4: (60, [(84, 110, AZUL), (216, 110, VERDE), (84, 290, VERDE), (216, 290, AZUL)]),
    5: (52, [(76, 92, AZUL), (224, 92, VERDE), (150, 200, ROJO), (76, 308, VERDE), (224, 308, AZUL)]),
    6: (52, [(88, 78, VERDE), (212, 78, VERDE), (88, 206, ROJO), (212, 206, ROJO), (88, 322, ROJO), (212, 322, ROJO)]),
    7: (41, [(62, 62, VERDE), (150, 104, VERDE), (238, 146, VERDE),
             (98, 240, ROJO), (202, 240, ROJO), (98, 338, ROJO), (202, 338, ROJO)]),
    8: (44, [(x, y, AZUL) for y in (54, 151, 249, 346) for x in (96, 204)]),
    9: (43, [(x, y, c) for y, c in ((78, VERDE), (200, ROJO), (322, AZUL)) for x in (54, 150, 246)]),
}


# ---- Bambúes ----

def tintes_de_cana():
    def uno(nombre, a, b, c, d):
        return (f'<linearGradient id="{nombre}" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="{a}"/>'
                f'<stop offset=".30" stop-color="{b}"/><stop offset=".62" stop-color="{c}"/>'
                f'<stop offset="1" stop-color="{d}"/></linearGradient>')
    return (uno("v", "#0d5630", "#3fa265", "#14713f", "#094425") + uno("a", "#123768", "#4d86cf", "#1d4e9e", "#102f5c")
            + uno("r", "#8e171c", "#e8605f", "#c2272d", "#760f13"))


def cana(x, y, largo, ancho, tinte, giro=0):
    """Una caña de dos tramos: se ensancha en los nudos y lleva una raya calada en cada tramo."""
    w, h = ancho / 2, largo / 2
    def tramo(a, b):
        m = (a + b) / 2
        return (f"M{f(-w)} {f(a)}Q{f(-w)} {f(a + w * .5)} {f(-w * .70)} {f(a + w * .75)}Q{f(-w * .58)} {f(m)} {f(-w * .70)} {f(b - w * .75)}"
                f"Q{f(-w)} {f(b - w * .5)} {f(-w)} {f(b)}H{f(w)}Q{f(w)} {f(b - w * .5)} {f(w * .70)} {f(b - w * .75)}"
                f"Q{f(w * .58)} {f(m)} {f(w * .70)} {f(a + w * .75)}Q{f(w)} {f(a + w * .5)} {f(w)} {f(a)}Z")
    s = f'<g transform="translate({f(x)} {f(y)}) rotate({f(giro)})">'
    s += f'<path fill="url(#{tinte})" d="{tramo(-h, -ancho * .045)}{tramo(ancho * .045, h)}"/>'
    for a, b in ((-h, 0), (0, h)):
        s += f'<path d="M0 {f(a + w * .9)}V{f(b - w * .9)}" stroke="{HUECO}" stroke-width="{f(ancho * .11)}" stroke-linecap="round" opacity=".92"/>'
    return s + "</g>"


def bambues(n):
    V, A, R = "v", "a", "r"
    if n == 2:
        return [(150, 108, 150, 50, V), (150, 292, 150, 50, A)]
    if n == 3:
        return [(150, 106, 148, 48, A), (88, 294, 148, 48, V), (212, 294, 148, 48, V)]
    if n == 4:
        return [(88, 106, 148, 48, A), (212, 106, 148, 48, V), (88, 294, 148, 48, V), (212, 294, 148, 48, A)]
    if n == 5:
        return [(66, 104, 144, 46, V), (234, 104, 144, 46, A), (150, 200, 144, 46, R), (66, 296, 144, 46, A), (234, 296, 144, 46, V)]
    if n == 6:
        return [(x, y, 148, 46, c) for y, c in ((106, V), (294, A)) for x in (62, 150, 238)]
    if n == 7:
        return [(150, 68, 112, 42, R)] + [(x, y, 112, 42, V if x != 150 else A) for y in (200, 332) for x in (62, 150, 238)]
    if n == 8:
        arriba = [(52, 108, 158, 40, V), (248, 108, 158, 40, V), (115, 112, 142, 38, V, 32), (185, 112, 142, 38, V, -32)]
        abajo = [(52, 292, 158, 40, A), (248, 292, 158, 40, A), (115, 288, 142, 38, A, -32), (185, 288, 142, 38, A, 32)]
        return arriba + abajo
    return [(x, y, 112, 42, {62: V, 150: R, 238: A}[x]) for y in (68, 200, 332) for x in (62, 150, 238)]


def hoja_de_planta(x, y, largo, ancho, giro, tinte, nervio="#e9f6df", op=.55):
    return (f'<g transform="translate({f(x)} {f(y)}) rotate({f(giro)})"><path fill="{tinte}" d="M0 0C{f(largo * .25)} {f(-ancho)} {f(largo * .7)} {f(-ancho * .7)} {f(largo)} 0'
            f'C{f(largo * .7)} {f(ancho * .5)} {f(largo * .25)} {f(ancho * .6)} 0 0Z"/>'
            f'<path d="M{f(largo * .08)} 0Q{f(largo * .5)} {f(-ancho * .16)} {f(largo * .94)} 0" fill="none" stroke="{nervio}" stroke-width="2.4" opacity="{op}"/></g>')


def bambu_uno():
    defs = tintes_de_cana() + ('<linearGradient id="h" x1="0" x2="1" y1="0" y2="1"><stop offset="0" stop-color="#58b56f"/>'
                              '<stop offset="1" stop-color="#0f6637"/></linearGradient>')
    s = ""
    for x, y, l, a, g in ((118, 150, 92, 20, 200), (118, 150, 104, 19, 158), (186, 96, 88, 18, -38), (186, 236, 104, 21, 22), (186, 236, 92, 19, -18)):
        s += hoja_de_planta(x, y, l, a, g, "url(#h)")
    tramos = [(30, 132), (138, 244), (250, 372)]
    for a, b in tramos:
        w = 35
        s += (f'<path fill="url(#v)" d="M{150 - w} {a}Q{150 - w * .74} {(a + b) / 2} {150 - w} {b}Q150 {b + 9} {150 + w} {b}Q{150 + w * .74} {(a + b) / 2} {150 + w} {a}Q150 {a + 9} {150 - w} {a}Z"/>'
              f'<path d="M{150 - w} {a}Q150 {a + 9} {150 + w} {a}" fill="none" stroke="{ROJO}" stroke-width="6.5" stroke-linecap="round"/>'
              f'<path d="M137 {a + 20}V{b - 14}" stroke="{HUECO}" stroke-width="5" stroke-linecap="round" opacity=".8"/>')
    return hoja(s, defs)


# ---- Dragón blanco ----

def blanco():
    s = f'<rect x="40" y="42" width="220" height="316" rx="16" fill="none" stroke="{AZUL}" stroke-width="13"/>'
    s += f'<rect x="66" y="68" width="168" height="264" rx="6" fill="none" stroke="{AZUL}" stroke-width="5"/>'
    for sx, sy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
        x, y = 150 - sx * 84, 200 - sy * 132
        s += (f'<path d="M{x} {y + sy * 52}H{x + sx * 30}V{y + sy * 30}H{x + sx * 52}V{y}" fill="none" stroke="{AZUL}" stroke-width="5"/>'
              f'<path d="M{x + sx * 13} {y + sy * 13}H{x + sx * 30}V{y + sy * 30}H{x + sx * 13}Z" fill="{AZUL}"/>')
    return hoja(s)


# ---- Flores ----

def radial(nombre, *paradas, c=(.5, .5), r=.5):
    p = "".join(f'<stop offset="{a}" stop-color="{b}"/>' for a, b in paradas)
    return f'<radialGradient id="{nombre}" cx="{c[0]}" cy="{c[1]}" r="{r}">{p}</radialGradient>'


def recto(nombre, *paradas, x=(0, 0), y=(0, 1)):
    p = "".join(f'<stop offset="{a}" stop-color="{b}"/>' for a, b in paradas)
    return f'<linearGradient id="{nombre}" x1="{x[0]}" x2="{x[1]}" y1="{y[0]}" y2="{y[1]}">{p}</linearGradient>'


def petalo(largo, ancho):
    """Del centro hacia arriba, con una muesca en la punta."""
    return (f"M0 0C{f(-ancho * .9)} {f(-largo * .25)} {f(-ancho * 1.05)} {f(-largo * .95)} {f(-ancho * .22)} {f(-largo)}"
            f"Q0 {f(-largo * .92)} {f(ancho * .22)} {f(-largo)}C{f(ancho * 1.05)} {f(-largo * .95)} {f(ancho * .9)} {f(-largo * .25)} 0 0Z")


def flor_de_ciruelo(x, y, r, g):
    s = f'<g transform="translate({f(x)} {f(y)}) rotate({f(g)})">'
    for i in range(5):
        s += f'<path transform="rotate({i * 72})" fill="url(#p)" stroke="#a81f4e" stroke-width="1.4" d="{petalo(r, r * .52)}"/>'
    for i in range(10):
        a, l = i * 36 + 12, r * (.46 if i % 2 else .36)
        px, py = gira(0, -l, math.radians(a))
        s += f'<path d="M0 0L{f(px)} {f(py)}" stroke="#8f1740" stroke-width="1.6"/><circle cx="{f(px)}" cy="{f(py)}" r="{f(r * .065)}" fill="#ffd45a"/>'
    return s + f'<circle r="{f(r * .13)}" fill="#8f1740"/></g>'


def ciruelo():
    defs = radial("p", (0, "#c9285f"), (.45, "#f06f9b"), (1, "#ffc6d8"), c=(.5, 1), r=1.05)
    defs += recto("t", (0, "#7a4a2c"), (1, "#3c2012"))
    s = ('<path fill="url(#t)" d="M40 392C74 330 86 286 124 246C160 208 196 176 214 110C222 82 236 56 262 34L270 42C250 66 242 88 236 116'
         'C228 156 212 186 190 214L244 196L248 206L176 236C150 262 128 284 112 322C104 344 92 370 78 392Z"/>'
         '<path fill="url(#t)" d="M118 262C96 238 78 214 60 168L70 164C88 200 108 226 134 242Z"/>')
    for x, y, r, g in ((92, 130, 56, 10), (206, 88, 50, -14), (222, 232, 54, 30), (128, 300, 46, -30)):
        s += flor_de_ciruelo(x, y, r, g)
    for x, y, r in ((262, 150, 13), (52, 232, 12), (160, 178, 12), (70, 62, 10)):
        s += f'<circle cx="{x}" cy="{y}" r="{r}" fill="#e8447a"/><circle cx="{x - r * .3:.1f}" cy="{y - r * .35:.1f}" r="{r * .38:.1f}" fill="#ffc6d8"/>'
    return hoja(s, defs)


def orquidea():
    defs = radial("o", (0, "#6d1f9a"), (.5, "#a94fd0"), (1, "#e6b6f2"), c=(.5, 1), r=1.1)
    defs += recto("h", (0, "#4fae5f"), (1, "#0c5a31"))
    s = ""
    for d in ("M138 396C112 330 62 268 22 250C74 300 104 346 122 396Z", "M146 396C142 300 88 190 40 142C108 230 126 320 130 396Z",
              "M152 396C164 322 220 262 284 236C228 292 184 342 170 396Z", "M148 396C158 300 206 200 268 150C208 236 176 320 164 396Z"):
        s += f'<path fill="url(#h)" d="{d}"/>'
    s += '<path d="M150 392C152 300 148 190 186 96" fill="none" stroke="#3e7d3c" stroke-width="7" stroke-linecap="round"/>'
    for x, y, r, g in ((180, 92, 66, 8), (110, 190, 58, -24), (206, 246, 50, 26)):
        s += f'<g transform="translate({x} {y}) rotate({g})">'
        for a, l, w in ((0, 1, .30), (128, .92, .27), (-128, .92, .27), (66, 1.02, .50), (-66, 1.02, .50)):
            s += (f'<path transform="rotate({a})" fill="url(#o)" stroke="#5a1780" stroke-width="1.5" d="M0 0C{f(-r * w)} {f(-r * .3)} {f(-r * w)} {f(-r * l * .8)} 0 {f(-r * l)}'
                  f'C{f(r * w)} {f(-r * l * .8)} {f(r * w)} {f(-r * .3)} 0 0Z"/>')
        s += (f'<path fill="#f6c343" stroke="#a8570f" stroke-width="1.5" d="M0 {f(-r * .10)}C{f(-r * .34)} {f(r * .02)} {f(-r * .30)} {f(r * .42)} 0 {f(r * .50)}C{f(r * .30)} {f(r * .42)} {f(r * .34)} {f(r * .02)} 0 {f(-r * .10)}Z"/>'
              f'<path fill="#b3203c" d="M0 {f(r * .06)}C{f(-r * .14)} {f(r * .14)} {f(-r * .12)} {f(r * .34)} 0 {f(r * .38)}C{f(r * .12)} {f(r * .34)} {f(r * .14)} {f(r * .14)} 0 {f(r * .06)}Z"/></g>')
    return hoja(s, defs)


def crisantemo():
    defs = radial("c", (0, "#b33c08"), (.45, "#f08a1c"), (1, "#ffd865"), c=(.5, 1), r=1.05)
    defs += recto("h", (0, "#4fae5f"), (1, "#0c5a31"))
    s = '<path d="M150 210C154 280 146 340 132 394" fill="none" stroke="#3e7d3c" stroke-width="10" stroke-linecap="round"/>'
    for x, y, l, a, g in ((146, 330, 118, 34, -24), (142, 352, 122, 34, 204), (150, 296, 88, 24, 168)):
        s += hoja_de_planta(x, y, l, a, g, "url(#h)")
    s += '<g transform="translate(150 156)">'
    for n, l, w, d in ((22, 138, 15, 0), (20, 114, 15, 9), (16, 88, 14, 3), (12, 62, 13, 12), (8, 38, 11, 5)):
        for i in range(n):
            s += (f'<path transform="rotate({f(i * 360 / n + d)})" fill="url(#c)" stroke="#a34a08" stroke-width="1.5" d="M0 0C{-w} {f(-l * .3)} {f(-w * 1.05)} {f(-l * .86)} 0 {-l}'
                  f'C{f(w * 1.05)} {f(-l * .86)} {w} {f(-l * .3)} 0 0Z"/>')
    return hoja(s + '<circle r="13" fill="#8f2f06"/></g>', defs)


def loto():
    defs = radial("l", (0, "#ffe9a8"), (.30, "#ffd3df"), (1, "#e0447e"), c=(.5, 1), r=1.0)
    defs += recto("h", (0, "#57b26b"), (1, "#0c5a3a")) + recto("g", (0, "#8fd0e6"), (1, "#2c79ad"))
    s = ('<path fill="url(#g)" opacity=".85" d="M14 330Q60 312 106 330T198 330T286 330V372Q240 388 194 372T102 372T14 372Z"/>'
         '<path fill="url(#h)" d="M20 322C50 280 250 280 280 322C250 356 50 356 20 322Z"/>'
         '<path d="M150 292V350M60 306L150 322L240 306M44 336L150 322L256 336" stroke="#d9f0cf" stroke-width="2.6" fill="none" opacity=".6"/>')
    s += '<g transform="translate(150 306)">'
    for angulos, l, w in (((-78, 78), 150, 30), ((-52, 52), 196, 40), ((-26, 26), 226, 46), ((0,), 240, 48), ((-64, 64), 124, 30), ((-38, 38), 158, 38), ((-13, 13), 172, 38)):
        for a in angulos:
            s += (f'<path transform="rotate({a})" fill="url(#l)" stroke="#b32a60" stroke-width="2" d="M0 0C{f(-w * 1.5)} {f(-l * .34)} {-w} {f(-l * .80)} 0 {-l}'
                  f'C{w} {f(-l * .80)} {f(w * 1.5)} {f(-l * .34)} 0 0Z"/>')
    return hoja(s + "</g>", defs)


# ---- Estaciones: un paisaje en toda la ficha ----

def paisaje(dentro, defs):
    marco = '<clipPath id="k"><rect x="14" y="14" width="272" height="372" rx="22"/></clipPath>'
    return hoja(f'<g clip-path="url(#k)">{dentro}</g><rect x="14" y="14" width="272" height="372" rx="22" fill="none" stroke="#5a4a30" stroke-width="3" opacity=".55"/>', defs + marco)


def copa(az, x, y, rx, ry, colores, n, r):
    """La copa de un árbol: manchas redondas, las de arriba más claras."""
    manchas = []
    for _ in range(n):
        g, d = az.uniform(0, math.tau), math.sqrt(az.random())
        manchas.append((x + math.cos(g) * d * rx, y + math.sin(g) * d * ry))
    manchas.sort(key=lambda p: -p[1])
    s = ""
    for px, py in manchas:
        t = min(max((py - y) / (2 * ry) + .5 + az.uniform(-.22, .22), 0), .999)
        s += f'<circle cx="{f(px)}" cy="{f(py)}" r="{f(az.uniform(.6, 1.1) * r)}" fill="{colores[int(t * len(colores))]}"/>'
    return s


def primavera():
    az = random.Random(4)
    defs = recto("s", (0, "#7cc4ee"), (.62, "#e4f4fb"), (1, "#fff3e2")) + recto("m", (0, "#8fb4cf"), (1, "#c3dbe2"))
    defs += recto("p", (0, "#9ed45e"), (1, "#3f8f3a")) + recto("t", (0, "#6d4630"), (1, "#3f2417"), x=(0, 1), y=(0, 0))
    s = '<path fill="url(#s)" d="M0 0H300V400H0Z"/><path fill="url(#m)" d="M0 262L62 196L104 236L170 166L236 232L300 190V320H0Z"/>'
    s += '<path fill="#ffffff" opacity=".85" d="M170 166L190 186L176 192L166 184L152 188Z"/><path fill="#8cc152" d="M0 278Q80 246 160 274T300 262V340H0Z"/>'
    s += '<path fill="url(#p)" d="M0 318Q90 282 190 312T300 304V400H0Z"/>'
    s += '<path fill="url(#t)" d="M96 360C112 310 110 260 96 214L112 206C118 232 124 244 130 250C140 232 156 216 176 200L186 210C160 234 144 262 146 292C146 322 150 342 160 360Z"/>'
    s += copa(az, 132, 128, 112, 84, ["#fff0f5", "#ffd3e2", "#fbb0cb", "#f08db2", "#d9669a"], 190, 15)
    for _ in range(26):
        x, y = az.uniform(24, 276), az.uniform(226, 380)
        s += f'<ellipse cx="{f(x)}" cy="{f(y)}" rx="4.6" ry="2.8" transform="rotate({az.randrange(180)} {f(x)} {f(y)})" fill="#ffc4d8"/>'
    return paisaje(s, defs)


def verano():
    defs = recto("s", (0, "#2b5fb0"), (.34, "#f08a4b"), (.56, "#ffd66b")) + recto("a", (0, "#ffb547"), (.35, "#e0683c"), (1, "#173a72"))
    defs += radial("l", (0, "#fffdf0"), (.16, "#fff0b0"), (.45, "#ffcf66"), (1, "#ff9a3d")) + recto("r", (0, "#2b1a2a"), (1, "#120b18"))
    s = '<path fill="url(#s)" d="M0 0H300V400H0Z"/><circle cx="168" cy="196" r="96" fill="url(#l)" opacity=".42"/><circle cx="168" cy="196" r="44" fill="#fff4c2"/>'
    for x, y, w, o in ((60, 92, 74, .8), (216, 70, 62, .7), (120, 128, 52, .6), (248, 140, 46, .6)):
        s += f'<ellipse cx="{x}" cy="{y}" rx="{w}" ry="7" fill="#ffb27a" opacity="{o}"/><ellipse cx="{x + 14}" cy="{y - 6}" rx="{f(w * .55)}" ry="6" fill="#ffd6a0" opacity="{o}"/>'
    s += '<path fill="url(#a)" d="M0 224H300V400H0Z"/><path fill="#6a4a72" d="M0 224L34 206L74 212L110 224Z"/>'
    az = random.Random(7)
    for i in range(30):
        y = 230 + i * 4.6
        w = 20 + i * 2.1 + az.uniform(-8, 8)
        s += f'<ellipse cx="{f(168 + az.uniform(-9, 9))}" cy="{f(y)}" rx="{f(w * .5)}" ry="1.9" fill="#fff0b4" opacity="{f(max(.95 - i * .025, .2))}"/>'
    s += '<path fill="url(#r)" d="M0 336Q70 318 128 346T300 374V400H0Z"/>'
    s += '<path d="M66 346C74 290 70 236 46 168" fill="none" stroke="#1a1020" stroke-width="11" stroke-linecap="round"/>'
    for g, l in ((-168, 74), (-138, 84), (-104, 74), (-66, 78), (-32, 90), (-4, 84), (22, 66), (164, 62)):
        r = math.radians(g)
        x, y = 46 + math.cos(r) * l, 166 + math.sin(r) * l + 22
        cx, cy = 46 + math.cos(r) * l * .6, 166 + math.sin(r) * l * .9 - 14
        s += f'<path fill="#1a1020" d="M46 166Q{f(cx)} {f(cy)} {f(x)} {f(y)}Q{f(cx)} {f(cy + 20)} 46 174Z"/>'
    return paisaje(s, defs)


def otono():
    az = random.Random(11)
    defs = recto("s", (0, "#cfe3ee"), (1, "#fdf0cf")) + recto("c", (0, "#f3dfb4"), (1, "#b98a52")) + recto("p", (0, "#d98a2b"), (1, "#7d3d12"))
    s = '<path fill="url(#s)" d="M0 0H300V400H0Z"/><circle cx="150" cy="196" r="70" fill="#fffbe6" opacity=".75"/>'
    s += '<path fill="url(#p)" d="M0 236H300V400H0Z"/><path fill="url(#c)" d="M143 232H157C168 282 214 340 262 400H38C86 340 132 282 143 232Z"/>'
    hojas = ["#ffe08a", "#ffb83d", "#f58a1f", "#dd5416", "#a82d12"]
    for x, y, w, h, rx, ry, r, n in ((122, 232, 4, 66, 26, 26, 8, 34), (180, 232, 4, 66, 26, 26, 8, 34), (88, 250, 8, 120, 46, 52, 12, 70),
                                     (214, 250, 8, 120, 46, 52, 12, 70), (30, 300, 16, 220, 74, 96, 19, 110), (272, 300, 16, 220, 74, 96, 19, 110)):
        s += f'<path fill="#4a2513" d="M{f(x - w * .6)} {y + 14}L{f(x - w * .35)} {f(y - h)}H{f(x + w * .35)}L{f(x + w * .6)} {y + 14}Z"/>'
        s += copa(az, x, y - h * .80, rx, ry, hojas, n, r)
    for _ in range(54):
        y = az.uniform(262, 388)
        x = az.uniform(18, 282)
        s += f'<ellipse cx="{f(x)}" cy="{f(y)}" rx="{f(2 + (y - 250) * .035)}" ry="{f(1.2 + (y - 250) * .018)}" transform="rotate({az.randrange(180)} {f(x)} {f(y)})" fill="{az.choice(hojas)}"/>'
    return paisaje(s, defs)


def invierno():
    az = random.Random(2)
    defs = recto("s", (0, "#0e2a66"), (.55, "#4f8fd0"), (1, "#d6ecfb")) + recto("m", (0, "#eaf5ff"), (1, "#8db8e0"))
    defs += recto("n", (0, "#ffffff"), (1, "#b7d3ee")) + recto("a", (0, "#2f6f8f"), (1, "#12384f"))
    defs += radial("l", (0, "#fffdf2"), (.34, "#f6f2dc"), (.36, "#dfeaff"), (1, "#4f8fd0"))
    s = '<path fill="url(#s)" d="M0 0H300V400H0Z"/><circle cx="222" cy="76" r="66" fill="url(#l)" opacity=".55"/><circle cx="222" cy="76" r="25" fill="#fffbe8"/>'
    s += '<path fill="url(#m)" d="M0 250L58 166L98 212L150 130L208 214L246 176L300 244V300H0Z"/><path fill="#5d8fc2" opacity=".55" d="M150 130L164 178L146 210L170 250L208 214ZM58 166L66 206L54 240L98 212ZM246 176L250 208L240 240L300 244Z"/>'
    s += '<path fill="url(#n)" d="M0 272Q80 240 160 268T300 256V400H0Z"/>'
    def abeto(x, y, h):
        t = f'<path fill="#3b2a22" d="M{f(x - h * .035)} {f(y)}H{f(x + h * .035)}V{f(y - h * .2)}H{f(x - h * .035)}Z"/>'
        for i, (a, w) in enumerate(((.10, .30), (.32, .245), (.53, .185), (.72, .125))):
            b, c = y - h * a, y - h * min(a + .38, 1)
            t += f'<path fill="url(#a)" d="M{f(x - h * w)} {f(b)}Q{f(x)} {f(b + h * .05)} {f(x + h * w)} {f(b)}L{f(x)} {f(c)}Z"/>'
            t += f'<path fill="#ffffff" d="M{f(x - h * w)} {f(b)}Q{f(x - h * w * .4)} {f(b - h * .02)} {f(x - h * w * .15)} {f(b - h * .09)}Q{f(x + h * w * .3)} {f(b - h * .10)} {f(x + h * w * .62)} {f(b - h * .10)}L{f(x)} {f(c)}Z" opacity=".94"/>'
        return t
    for x, y, h in ((36, 292, 104), (262, 286, 112), (104, 300, 84), (212, 304, 92), (62, 352, 176), (244, 366, 188), (150, 340, 118)):
        s += abeto(x, y, h)
    s += '<path fill="url(#n)" d="M0 352Q90 326 170 350T300 346V400H0Z"/>'
    for _ in range(64):
        s += f'<circle cx="{f(az.uniform(18, 282))}" cy="{f(az.uniform(20, 380))}" r="{f(az.uniform(1.6, 4))}" fill="#ffffff" opacity=".9"/>'
    return paisaje(s, defs)


# ---- Adornos de la pantalla donde se elige la torre ----

def esquinas():
    """Una greca que dobla la esquina, con volutas de nube."""
    def voluta(x, y, r, s):
        return f'M{x} {y}c0 {f(-r * s)} {f(r * 1.5)} {f(-r * s)} {f(r * 1.5)} {f(r * .2 * s)}c0 {f(r * .95 * s)} {f(-r * 1.1)} {f(r * .8 * s)} {f(-r * 1.0)} 0c.5 {f(-r * .45 * s)} {f(r * .55)} {f(-r * .3 * s)} {f(r * .45)} {f(r * .1 * s)}'
    d = "M24 396V60Q24 24 60 24H396M48 340V92H92V48H340M48 132H132V48M72 340V156H156V72H340"
    d += voluta(60, 348, 30, 1) + voluta(348, 62, 30, -1)
    for i, (sx, sy) in enumerate(((1, 1), (-1, 1), (1, -1), (-1, -1))):
        g = f'translate({0 if sx > 0 else 420} {0 if sy > 0 else 420}) scale({sx} {sy})'
        trazos = "".join(f'<path d="{d}" transform="translate({a} {a})" fill="none" stroke="{c}" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>'
                         for a, c in ((3, "#3a2007"), (0, "#e9bd62")))
        (AQUI / f"esquina-{i + 1}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 420" width="420" height="420"><g transform="{g}" opacity=".50">{trazos}</g></svg>\n', encoding="utf-8", newline="\n")


def tintar(nombre, cambios):
    ruta = AQUI / f"{nombre}.svg"
    t = ruta.read_text(encoding="utf-8")
    ruta.write_text(re.sub("#[0-9a-f]{6}", lambda m: cambios(m.group(0)), t), encoding="utf-8", newline="\n")


def main():
    escribe("circulo-1", hoja(circulo_uno()))
    for n, (r, sitios) in CIRCULOS.items():
        escribe(f"circulo-{n}", hoja("".join(moneda(x, y, r, c) for x, y, c in sitios)))
    escribe("bambu-1", bambu_uno())
    for n in range(2, 10):
        escribe(f"bambu-{n}", hoja("".join(cana(*c) for c in bambues(n)), tintes_de_cana()))
    escribe("blanco", blanco())
    for nombre, hace in (("ciruelo", ciruelo), ("orquidea", orquidea), ("crisantemo", crisantemo), ("loto", loto),
                         ("primavera", primavera), ("verano", verano), ("otono", otono), ("invierno", invierno)):
        escribe(nombre, hace())
    esquinas()
    rojos = {"#cf3340", "#c2272d"}
    for n in range(1, 10):
        tintar(f"caracter-{n}", lambda c: ROJO if c in rojos else TINTA)
    for nombre, color in (("este", VERDE), ("sur", ROJO), ("oeste", TINTA), ("norte", AZUL), ("rojo", ROJO), ("verde", VERDE)):
        tintar(nombre, lambda c, color=color: color if c != "#ffffff" else c)


if __name__ == "__main__":
    main()
