"""Draw the launcher icon: 东北 in white on the night sky over the Amur, in the
game's own font. Writes android/app/src/main/res/mipmap-*/ic_launcher.png.

Run from the repository root with a Python that has Pillow:
    python -I tools/android/make_icon.py
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd()
FONT = ROOT / "assets/fonts/NotoSansSC-VF.ttf"
SIZES = {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}


def icon(px: int) -> Image.Image:
    big = 512
    im = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, big - 1, big - 1), radius=96, fill=(22, 30, 44, 255))
    # The frozen river: a pale band low across the square.
    d.rectangle((0, 370, big, 420), fill=(170, 186, 204, 255))
    font = ImageFont.truetype(str(FONT), 200)
    try:
        font.set_variation_by_axes([800])
    except Exception:
        pass
    text = "东北"
    box = d.textbbox((0, 0), text, font=font)
    w, h = box[2] - box[0], box[3] - box[1]
    d.text(((big - w) / 2 - box[0], 150 - h / 2 - box[1] + 40), text, font=font, fill=(245, 246, 248, 255))
    d.rectangle((96, 330, big - 96, 342), fill=(196, 48, 40, 255))
    return im.resize((px, px), Image.LANCZOS)


for name, px in SIZES.items():
    out = ROOT / f"android/app/src/main/res/mipmap-{name}/ic_launcher.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    icon(px).save(out)
    print(out, px)
