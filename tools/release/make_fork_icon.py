# -*- coding: utf-8 -*-
"""生成二创版图标：青绿圆角方底 + 白色「青」字。输出多尺寸 ICO 与 256 PNG。"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ICON_DIR = os.path.join(ROOT, "apps", "windows", "tsf", "resources")
ASSET_DIR = os.path.join(ROOT, "assets", "icon")
os.makedirs(ICON_DIR, exist_ok=True)

BG = (46, 139, 124, 255)      # 青绿
FG = (255, 255, 255, 255)
TEXT = "青"
SIZES = [16, 20, 24, 32, 48, 64, 128, 256]


def find_font(size):
    candidates = [
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simkai.ttf",
        r"C:\Windows\Fonts\Deng.ttf",
    ]
    for path in candidates:
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size)
            except OSError:
                continue
    return ImageFont.load_default()


def rounded_mask(size, radius):
    mask = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(mask)
    d.rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    return mask


def render(size):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    radius = max(4, size // 5)
    base = Image.new("RGBA", (size, size), BG)
    mask = rounded_mask(size, radius)
    img.paste(base, (0, 0), mask)

    # 字号随尺寸微调，留内边距
    font = find_font(int(size * 0.62))
    d = ImageDraw.Draw(img)
    bbox = d.textbbox((0, 0), TEXT, font=font)
    w = bbox[2] - bbox[0]
    h = bbox[3] - bbox[1]
    x = (size - w) / 2 - bbox[0]
    y = (size - h) / 2 - bbox[1] - size * 0.02
    d.text((x, y), TEXT, font=font, fill=FG)
    return img


frames = [render(s) for s in SIZES]
ico_path = os.path.join(ICON_DIR, "qingjian.ico")
frames[-1].save(ico_path, format="ICO", sizes=[(s, s) for s in SIZES])
png_path = os.path.join(ASSET_DIR, "qingjian-fork.png")
frames[-1].save(png_path, format="PNG")
print("ICO:", ico_path, os.path.getsize(ico_path), "bytes")
print("PNG:", png_path, os.path.getsize(png_path), "bytes")
