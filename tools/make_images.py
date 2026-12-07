# Draws assets/bell.png (the bell under the pointer) and assets/sign.png (the YukaTech sign on
# the tree) from assets/yukatech-logo.webp. Needs Pillow. Run from anywhere:
#   python3 tools/make_images.py
import math, os, sys
from PIL import Image, ImageDraw, ImageFilter, ImageChops

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OUT = 4          # PNG pixels per layout pixel (sharp on HiDPI)
SS = 4           # extra supersampling while drawing
K = OUT * SS

def P(x, y): return (x * K, y * K)

def ellipse(d, cx, cy, rx, ry, **kw):
    d.ellipse([ (cx - rx) * K, (cy - ry) * K, (cx + rx) * K, (cy + ry) * K ], **kw)

def rotated_ellipse_poly(cx, cy, rx, ry, deg, n=60):
    a = math.radians(deg)
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        x, y = rx * math.cos(t), ry * math.sin(t)
        pts.append(P(cx + x * math.cos(a) - y * math.sin(a), cy + x * math.sin(a) + y * math.cos(a)))
    return pts

def shaded(size, mask, cx, hw_at, light, dark, hi=-0.35):
    """Fill mask with a metal look lit from the upper left."""
    w, h = size
    grad = Image.new("RGB", (w, h))
    px = grad.load()
    for y in range(h):
        hw = max(hw_at(y / K), 0.5) * K
        for x in range(w):
            t = (x - cx * K) / hw
            b = max(0.0, min(1.0, 1 - 0.6 * (t - hi) ** 2))
            b *= 1 - 0.18 * (y / h)
            px[x, y] = tuple(int(dark[i] + (light[i] - dark[i]) * b) for i in range(3))
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    img.paste(grad, (0, 0), mask)
    return img

def smooth(points, steps=12):
    """Catmull-Rom through points."""
    out = []
    pts = [points[0]] + points + [points[-1]]
    for i in range(1, len(pts) - 2):
        p0, p1, p2, p3 = pts[i - 1], pts[i], pts[i + 1], pts[i + 2]
        for s in range(steps):
            t = s / steps
            out.append(tuple(0.5 * ((2 * p1[k]) + (-p0[k] + p2[k]) * t + (2 * p0[k] - 5 * p1[k] + 4 * p2[k] - p3[k]) * t * t
                                    + (-p0[k] + 3 * p1[k] - 3 * p2[k] + p3[k]) * t ** 3) for k in range(2)))
    out.append(points[-1])
    return out

RED, RED_DARK, RED_LIGHT = (200, 30, 35), (130, 12, 20), (240, 80, 70)
GREEN, GREEN_DARK = (60, 140, 55), (25, 85, 35)
GOLD_L, GOLD_D = (255, 228, 130), (150, 100, 20)

def bow(img, cx, cy, scale=1.0):
    d = ImageDraw.Draw(img)
    s = scale
    # tails
    for side in (-1, 1):
        d.polygon([P(cx + side * 1 * s, cy + 1 * s), P(cx + side * 6 * s, cy + 9 * s),
                   P(cx + side * 4 * s, cy + 10 * s), P(cx + side * 3.5 * s, cy + 8 * s), P(cx, cy + 2 * s)], fill=RED_DARK)
    # loops
    for side in (-1, 1):
        d.polygon(rotated_ellipse_poly(cx + side * 5 * s, cy - 1 * s, 5.2 * s, 3.2 * s, side * -18), fill=RED)
        d.polygon(rotated_ellipse_poly(cx + side * 5.5 * s, cy - 1.2 * s, 2.6 * s, 1.4 * s, side * -18), fill=RED_DARK)
    # knot / berry
    ellipse(d, cx, cy, 2.3 * s, 2.3 * s, fill=(190, 20, 25))
    ellipse(d, cx - 0.7 * s, cy - 0.8 * s, 0.8 * s, 0.7 * s, fill=(255, 150, 140))

def leaves(img, cx, cy, scale=1.0):
    d = ImageDraw.Draw(img)
    s = scale
    for deg, dx in ((-35, -5), (35, 5), (-80, -1.5)):
        d.polygon(rotated_ellipse_poly(cx + dx * s, cy - 3 * s, 4.5 * s, 1.8 * s, deg), fill=GREEN_DARK)
        d.polygon(rotated_ellipse_poly(cx + dx * s, cy - 3.2 * s, 3.6 * s, 1.0 * s, deg), fill=GREEN)

# ---------------- bell ----------------
BW, BH = 44, 50
CX = 22
size = (BW * K, BH * K)
img = Image.new("RGBA", size, (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# hanging ring: the pointer is at its top (22, 1)
d.ellipse([P(CX - 2.6, 1), P(CX + 2.6, 6.2)], outline=(170, 120, 30), width=int(1.3 * K))

prof = [(10, 3.5), (12, 7.5), (16, 9.6), (22, 10.6), (28, 12.4), (33, 15.2), (37, 18.6), (39.5, 20.5)]
curve = smooth(prof)
def hw_at(y):
    if y <= curve[0][0]: return curve[0][1]
    for (y0, w0), (y1, w1) in zip(curve, curve[1:]):
        if y0 <= y <= y1:
            return w0 + (w1 - w0) * (y - y0) / max(y1 - y0, 1e-6)
    return curve[-1][1]
right = [P(CX + w, y) for y, w in curve]
left = [P(CX - w, y) for y, w in reversed(curve)]
top = [P(CX + 3.5 * math.cos(a), 10 - 2.2 * math.sin(a)) for a in [math.pi * i / 10 for i in range(11)]]
mask = Image.new("L", size, 0)
ImageDraw.Draw(mask).polygon(right + left + top, fill=255)
# clapper and inner mouth sit behind the rim
d.ellipse([P(CX - 3.2, 39), P(CX + 3.2, 45.4)], fill=(120, 130, 40))
ellipse(d, CX - 1, 41, 1.1, 1.0, fill=(220, 230, 150))
body = shaded(size, mask, CX, hw_at, GOLD_L, GOLD_D)
img = Image.alpha_composite(img, body)
d = ImageDraw.Draw(img)
# rim
rim = Image.new("L", size, 0)
ImageDraw.Draw(rim).ellipse([P(CX - 21.2, 37.2), P(CX + 21.2, 43.2)], fill=255)
img = Image.alpha_composite(img, shaded(size, rim, CX, lambda y: 21, (250, 210, 110), (130, 85, 15)))
d = ImageDraw.Draw(img)
ellipse(d, CX, 40.6, 17.5, 2.0, fill=(95, 55, 10))
d.ellipse([P(CX - 3, 39.6), P(CX + 3, 45.2)], fill=(140, 150, 50))
ellipse(d, CX - 1, 41.6, 1.1, 0.9, fill=(225, 235, 160))
# bead line around the bell
for i in range(-14, 15):
    t = i / 14.0
    y = 33.5 + 1.2 * (1 - t * t)
    x = CX + t * (hw_at(33.5) - 0.8)
    ellipse(d, x, y, 0.75, 0.75, fill=(250, 235, 190))
# shine
shine = Image.new("RGBA", size, (0, 0, 0, 0))
ImageDraw.Draw(shine).polygon(rotated_ellipse_poly(CX - 4.5, 22, 1.6, 8, 8), fill=(255, 250, 220, 150))
img = Image.alpha_composite(img, shine.filter(ImageFilter.GaussianBlur(K * 0.8)))
leaves(img, CX, 11.5, 1.0)
bow(img, CX, 11.5, 1.0)
img.resize((BW * OUT, BH * OUT), Image.LANCZOS).save(ROOT + "/assets/bell.png")

# ---------------- sign ----------------
SW, SH = 120, 66
size = (SW * K, SH * K)
img = Image.new("RGBA", size, (0, 0, 0, 0))
d = ImageDraw.Draw(img)
HX = SW / 2
# ribbons from the hook to the plaque corners
for x2 in (16, SW - 16):
    d.line([P(HX, 5), P(x2, 27)], fill=RED_DARK, width=int(2.6 * K))
    d.line([P(HX, 5), P(x2, 27)], fill=RED, width=int(1.6 * K))
# hook ring: the hanging point is its top (60, 1)
d.ellipse([P(HX - 2.4, 1), P(HX + 2.4, 5.8)], outline=(170, 120, 30), width=int(1.2 * K))
# plaque with a soft shadow
sh = Image.new("RGBA", size, (0, 0, 0, 0))
ImageDraw.Draw(sh).rounded_rectangle([P(4, 26), P(SW - 4, SH - 1)], radius=8 * K, fill=(0, 0, 0, 110))
img = Image.alpha_composite(img, sh.filter(ImageFilter.GaussianBlur(K * 1.2)))
d = ImageDraw.Draw(img)
d.rounded_rectangle([P(3, 24), P(SW - 3, SH - 3)], radius=8 * K, fill=(202, 160, 60))
d.rounded_rectangle([P(4.6, 25.6), P(SW - 4.6, SH - 4.6)], radius=6.6 * K, fill=(255, 253, 248))
d.rounded_rectangle([P(6.4, 27.4), P(SW - 6.4, SH - 6.4)], radius=5.2 * K, outline=(205, 35, 40), width=int(0.6 * K))
logo = Image.open(ROOT + "/assets/yukatech-logo.webp").convert("RGBA")
lw = 100
lh = lw * logo.height / logo.width
logo = logo.resize((int(lw * K), int(lh * K)), Image.LANCZOS)
img.alpha_composite(logo, (int((SW - lw) / 2 * K), int((24 + (SH - 3 - 24 - lh) / 2) * K)))
d = ImageDraw.Draw(img)
leaves(img, HX, 8.5, 0.9)
bow(img, HX, 8.5, 0.9)
img.resize((SW * OUT, SH * OUT), Image.LANCZOS).save(ROOT + "/assets/sign.png")
print("ok")
