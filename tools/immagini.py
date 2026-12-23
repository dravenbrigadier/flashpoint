#!/usr/bin/env python3
"""Disegna icona, immagini dell'installer e copertina del README. Servono Chrome, playwright e Pillow."""
import os, json
from PIL import Image
from playwright.sync_api import sync_playwright
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
M = json.load(open(f"{R}/ui/mappa.json"))
font = f"<style>@font-face{{font-family:B;src:url(file://{os.path.abspath(R)}/ui/fonts/bodoni.woff2);font-weight:400 900}}@font-face{{font-family:T;src:url(file://{os.path.abspath(R)}/ui/fonts/instrument.woff2);font-weight:400 700}}*{{margin:0;box-sizing:border-box}}body{{background:transparent;color:#f5ead9}}</style>"
luci = "".join(f'<circle cx="{x}" cy="{y}" r="34" fill="url(#g)"/><circle cx="{x}" cy="{y}" r="2.6" fill="#ffe2b0"/>' for _, x, y in M["luci"])
def italia(stile): return f'<svg viewBox="40 0 920 1000" style="{stile}"><defs><radialGradient id="g"><stop offset="0" stop-color="#ffc878" stop-opacity=".75"/><stop offset=".4" stop-color="#f09a3e" stop-opacity=".25"/><stop offset="1" stop-color="#e07a20" stop-opacity="0"/></radialGradient></defs><path d="{M["costa"]}" fill="none" stroke="#f0a24a" stroke-opacity=".09" stroke-width="16"/>' + "".join(f'<path d="{r["d"]}" fill="#33241d"/>' for r in M["regioni"]) + f'<path d="{M["interni"]}" fill="none" stroke="#7a573a"/><path d="{M["costa"]}" fill="none" stroke="#c08a50" stroke-width="1.6"/>{luci}</svg>'
def icona(n):
    # Piccola: solo la F e il punto, senza alone
    al = "" if n < 40 else "radial-gradient(circle at 73% 73%,rgba(255,120,60,.55),rgba(255,140,60,.16) 32%,transparent 52%),"
    return f'<div style="width:{n}px;height:{n}px;border-radius:{n*.2}px;background:{al}#1d1512;position:relative;overflow:hidden"><b style="position:absolute;left:{n*.15}px;top:{n*-.02}px;font:{800 if n<40 else 700} {n*.86}px/{n}px B;color:#f7ecdb;font-variation-settings:\'opsz\' {11 if n<70 else 28}">F</b><i style="position:absolute;left:{n*.63}px;top:{n*.63}px;width:{n*.21}px;height:{n*.21}px;border-radius:50%;background:#ff5b45"></i></div>'
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get("CHROME", "/usr/bin/google-chrome"))
    def foto(h, w, a, f, s=1):
        t = f"{R}/target/_i.html"; os.makedirs(f"{R}/target", exist_ok=True); open(t, "w").write(font + h)
        g = b.new_page(viewport=dict(width=w, height=a), device_scale_factor=s); g.goto("file://" + os.path.abspath(t)); g.evaluate("document.fonts.ready"); g.wait_for_timeout(300); g.screenshot(path=f, omit_background=True); g.close(); return Image.open(f)
    D = [16, 20, 24, 32, 48, 64, 128, 256]; im = {n: foto(icona(n), n, n, f"{R}/target/_{n}.png").convert("RGBA") for n in D}
    im[32].save(f"{R}/icons/32x32.png"); im[128].save(f"{R}/icons/128x128.png"); im[256].save(f"{R}/icons/icon.png")
    im[256].save(f"{R}/icons/icon.ico", sizes=[(n, n) for n in D], append_images=[im[n] for n in D[:-1]])
    foto(f'<div style="width:164px;height:314px;background:#14100f;position:relative;overflow:hidden">{italia("position:absolute;left:4px;top:92px;width:156px")}<b style="position:absolute;left:12px;top:18px;font:700 28px/1 B">Flashpoint</b></div>', 164, 314, f"{R}/target/_l.png").convert("RGB").save(f"{R}/installer/lato.bmp")
    foto(f'<div style="width:150px;height:57px;background:#fff;position:relative"><div style="position:absolute;right:8px;top:8px">{icona(40)}</div></div>', 150, 57, f"{R}/target/_t.png").convert("RGB").save(f"{R}/installer/testata.bmp")
    foto(f'<div style="width:1280px;height:460px;background:#14100f;position:relative;overflow:hidden">{italia("position:absolute;right:70px;top:8px;height:444px")}<div style="position:absolute;left:72px;top:142px"><b style="font:700 104px/1 B;letter-spacing:-.01em">Flashpoint</b><p style="font:400 27px/1.4 T;color:#d9c7b2;margin-top:18px">Le notizie dall\'Italia e dal mondo,<br>raccolte da fonti libere.</p></div></div>', 1280, 460, f"{R}/docs/copertina.png", 1.5).convert("RGB").save(f"{R}/docs/copertina.jpg", quality=88); os.remove(f"{R}/docs/copertina.png")
    b.close()
