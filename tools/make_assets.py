#!/usr/bin/env python3
"""Generate print.png and demo.gif reflecting the CRT-blue UI (PIL only)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BG, PANEL, BLUE, SKY, TXT, MUT = (2, 6, 23), (15, 23, 42), (37, 99, 235), (56, 189, 248), (219, 234, 254), (147, 197, 253)


def font(size, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]:
        try:
            return ImageFont.truetype(p, size)
        except OSError:
            pass
    return ImageFont.load_default()


ITEMS = [
    ("2003", "Fan forum thread archive", "8.12", "web2-rise · communities"),
    ("1998", "Dial-up portal front page", "8.07", "early-web · portals"),
    ("1993", "First homepage sketch", "7.73", "pioneers · origins"),
    ("2006", "Photo blog daily series", "8.05", "web2-rise · blogs"),
    ("2009", "Community wiki main page", "8.05", "social-mobile · communities"),
    ("2005", "Flash game splash page", "7.65", "web2-rise · games"),
]


def frame(d, x, y, w, h, item, glow=False):
    year, title, score, meta = item
    d.rounded_rectangle([x, y, x + w, y + h], 12, fill=PANEL, outline=SKY if glow else BLUE, width=3 if glow else 2)
    d.rounded_rectangle([x, y, x + w, y + 34], 12, fill=BLUE)
    d.rectangle([x, y + 20, x + w, y + 34], fill=BLUE)
    d.text((x + 12, y + 8), f"{year} · {meta}", font=font(13, True), fill=(255, 255, 255))
    d.text((x + w - 52, y + 8), "_ □ ×", font=font(13), fill=(255, 255, 255))
    d.text((x + 14, y + 52), title, font=font(17, True), fill=TXT)
    d.rounded_rectangle([x + 14, y + h - 48, x + 130, y + h - 14], 16, fill=BLUE)
    d.text((x + 28, y + h - 40), f"score {score}", font=font(15, True), fill=(255, 255, 255))
    d.line([x + 14, y + 92, x + 14, y + h - 60], fill=SKY, width=3)
    d.text((x + 26, y + 96), "context card:\nera · theme · notes", font=font(13), fill=MUT)


def render(highlight=-1, w=1200, h=760):
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img)
    for y in range(0, h, 4):  # CRT scanlines
        d.line([0, y, w, y], fill=(8, 20, 44))
    d.text((44, 34), "ARA 1395 · Internet Memory Curator", font=font(34, True), fill=TXT)
    d.text((44, 82), "Exhibition wall from local metadata — never fetches a URL", font=font(17), fill=MUT)
    for i, (label, val) in enumerate([("items", "10"), ("unique", "9"), ("duplicates", "1"), ("mean", "7.22")]):
        x = 44 + i * 200
        d.rounded_rectangle([x, 120, x + 180, 205], 18, fill=PANEL, outline=(30, 58, 138), width=2)
        d.text((x + 18, 132), val, font=font(36, True), fill=(125, 211, 252))
        d.text((x + 18, 178), label.upper(), font=font(13), fill=MUT)
    # old-browser chrome hero
    d.rounded_rectangle([44, 228, w - 44, h - 36], 14, fill=(11, 18, 38), outline=(51, 65, 85), width=3)
    d.rounded_rectangle([44, 228, w - 44, 282], 14, fill=(51, 65, 85))
    d.rectangle([44, 260, w - 44, 282], fill=(51, 65, 85))
    for i, c in enumerate([SKY, (100, 116, 139), (100, 116, 139)]):
        d.ellipse([66 + i * 30, 246, 82 + i * 30, 262], fill=c)
    d.rounded_rectangle([170, 240, w - 80, 270], 5, fill=(226, 232, 240))
    d.text((184, 246), "http://museum.example/exhibition-wall", font=font(15), fill=(15, 23, 42))
    for i, item in enumerate(ITEMS):
        x = 70 + (i % 3) * 360
        y = 308 + (i // 3) * 205
        frame(d, x, y, 336, 182, item, glow=(i == highlight))
    return img


def main():
    ASSETS.mkdir(exist_ok=True)
    render().save(ASSETS / "print.png")
    frames = [render(highlight=i % len(ITEMS), w=900, h=570) for i in range(6)]
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:],
                   duration=450, loop=0)
    print("wrote assets/print.png and assets/demo.gif")


if __name__ == "__main__":
    main()
