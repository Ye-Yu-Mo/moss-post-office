#!/usr/bin/env python3
"""Compose postcard-set collages from existing AI art (no new generation).

Each collage: two postcard fronts, pinned at slight angles with paper shadows,
and the two NPC portraits as round stamps on the lower corners.

Usage: python3 tools/compose_sets.py
"""
import os
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "web", "public", "assets")
SETS = {
    "town": (["postcard-hello", "postcard-stamp"], ["avatar-b_moss", "avatar-b_box"]),
    "starport": (["postcard-route", "postcard-star"], ["avatar-b_night", "avatar-b_star"]),
    "mistlake": (["postcard-weather", "postcard-night"], ["avatar-b_boat", "avatar-b_snail"]),
    "rain": (["postcard-rain", "postcard-thanks"], ["avatar-b_plane", "avatar-b_mushroom"]),
}


def rounded(im, radius):
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, im.size[0], im.size[1]), radius=radius, fill=255)
    out = im.convert("RGBA")
    out.putalpha(mask)
    return out


def shadow(size, radius, blur=14, opacity=90):
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    ImageDraw.Draw(layer).rounded_rectangle(
        (0, 0, size[0], size[1]), radius=radius, fill=(45, 38, 28, opacity)
    )
    return layer.filter(ImageFilter.GaussianBlur(blur))


def place_card(canvas, path, xy, size, angle):
    im = Image.open(path).convert("RGB").resize(size, Image.LANCZOS)
    card = rounded(im, 18)
    card = card.rotate(angle, expand=True, resample=Image.BICUBIC)
    sh = shadow(card.size, 18, blur=16, opacity=110).rotate(angle, expand=True, resample=Image.BICUBIC)
    canvas.alpha_composite(sh, (xy[0] + 6, xy[1] + 10))
    canvas.alpha_composite(card, xy)


def place_portrait(canvas, path, xy, size):
    im = Image.open(path).convert("RGB").resize((size, size), Image.LANCZOS)
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, size, size), fill=255)
    ring = Image.new("RGBA", (size + 12, size + 12), (0, 0, 0, 0))
    ImageDraw.Draw(ring).ellipse((0, 0, size + 12, size + 12), fill=(249, 240, 219, 255))
    canvas.alpha_composite(ring, (xy[0] - 6, xy[1] - 6))
    face = im.convert("RGBA")
    face.putalpha(mask)
    canvas.alpha_composite(face, xy)


def main():
    for set_id, (postcards, portraits) in SETS.items():
        canvas = Image.new("RGBA", (1200, 640), (247, 238, 214, 255))
        # subtle paper border
        d = ImageDraw.Draw(canvas)
        d.rounded_rectangle((10, 10, 1190, 630), radius=26, outline=(214, 197, 166, 255), width=2)
        place_card(canvas, os.path.join(ASSETS, postcards[0] + ".webp"), (70, 82), (500, 333), -3)
        place_card(canvas, os.path.join(ASSETS, postcards[1] + ".webp"), (640, 104), (500, 333), 2.5)
        place_portrait(canvas, os.path.join(ASSETS, portraits[0] + ".webp"), (92, 430), 142)
        place_portrait(canvas, os.path.join(ASSETS, portraits[1] + ".webp"), (952, 414), 142)
        out = os.path.join(ASSETS, f"set-{set_id}.webp")
        canvas.convert("RGB").save(out, "WEBP", quality=84, method=6)
        print(out, os.path.getsize(out) // 1024, "KB")


if __name__ == "__main__":
    main()
