"""Menggambar sprite awal Escape Nusakambangan sebagai PNG.

Hasil disimpan di assets/png/ lalu dikonversi ke raw RGBA oleh png_to_rgba.py.
Sprite ini sengaja gelap: siluet Kawuk hampir hitam dengan mata merah menyala.
"""

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
PNG_DIR = ROOT / "assets" / "png"

BODY = (20, 24, 28, 255)
RIM = (42, 45, 51, 255)
CLAW = (74, 79, 87, 255)
EYE = (200, 31, 42, 255)
EYE_GLOW = (255, 90, 90, 255)
MOUTH = (120, 20, 25, 255)
UNIFORM = (74, 79, 87, 255)
STRIPE = (125, 106, 74, 255)
SKIN = (138, 111, 90, 255)
HAIR = (20, 16, 14, 255)


def kawuk(step: int = 0, attack: bool = False) -> Image.Image:
    img = Image.new("RGBA", (24, 24), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    draw.polygon([(0, 11), (8, 8), (8, 15)], fill=BODY)
    draw.ellipse([4, 7, 17, 19], fill=BODY)
    draw.ellipse([14, 5, 22, 14], fill=BODY)
    draw.rectangle([21, 9, 23, 13], fill=BODY)
    for x, y in [(9, 7), (11, 6), (13, 6), (16, 5), (18, 5)]:
        draw.point((x, y), fill=RIM)
    draw.rectangle([6, 17 + step, 9, 22 + step], fill=BODY)
    draw.rectangle([11, 17 - step, 14, 22 - step], fill=BODY)
    for x, y in [(6, 22 + step), (8, 22 + step), (11, 22 - step), (13, 22 - step)]:
        draw.point((x, y), fill=CLAW)

    draw.rectangle([19, 8, 20, 9], fill=EYE)
    draw.point((19, 8), fill=EYE_GLOW)
    draw.rectangle([19, 11, 20, 12], fill=EYE)
    draw.point((19, 11), fill=EYE_GLOW)

    if attack:
        draw.rectangle([21, 12, 23, 14], fill=MOUTH)
        draw.point((22, 13), fill=EYE_GLOW)
    return img


def tahanan(step: int = 0) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    draw.rectangle([4, 6, 11, 12], fill=UNIFORM)
    draw.rectangle([4, 8, 11, 8], fill=STRIPE)
    draw.rectangle([4, 11, 11, 11], fill=STRIPE)
    draw.ellipse([5, 1, 10, 6], fill=SKIN)
    draw.rectangle([5, 1, 10, 2], fill=HAIR)
    draw.point((3, 8 + step), fill=SKIN)
    draw.point((12, 8 - step), fill=SKIN)
    draw.rectangle([5, 12, 6, 14 - step], fill=UNIFORM)
    draw.rectangle([9, 12, 10, 14 + step], fill=UNIFORM)
    return img


def ascii_preview(img: Image.Image) -> str:
    rows = []
    for y in range(img.height):
        row = ""
        for x in range(img.width):
            r, g, b, a = img.getpixel((x, y))
            if a == 0:
                row += "."
            elif (r, g, b) == EYE[:3] or (r, g, b) == EYE_GLOW[:3]:
                row += "E"
            elif (r, g, b) == MOUTH[:3]:
                row += "M"
            else:
                row += "#"
        rows.append(row)
    return "\n".join(rows)


SPRITES = {
    "kawuk_idle_0": kawuk(0),
    "kawuk_idle_1": kawuk(1),
    "kawuk_walk_0": kawuk(2),
    "kawuk_walk_1": kawuk(0),
    "kawuk_walk_2": kawuk(2),
    "kawuk_walk_3": kawuk(0),
    "kawuk_attack_0": kawuk(0, attack=True),
    "kawuk_attack_1": kawuk(2, attack=True),
    "tahanan_idle": tahanan(0),
    "tahanan_walk_0": tahanan(2),
    "tahanan_walk_1": tahanan(0),
}

if __name__ == "__main__":
    PNG_DIR.mkdir(parents=True, exist_ok=True)
    for name, image in SPRITES.items():
        image.save(PNG_DIR / f"{name}.png")
    print(ascii_preview(SPRITES["kawuk_idle_0"]))
    print()
    print(ascii_preview(SPRITES["tahanan_idle"]))
    print(f"\n{len(SPRITES)} sprite ditulis ke {PNG_DIR}")
