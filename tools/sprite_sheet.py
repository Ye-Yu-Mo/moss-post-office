#!/usr/bin/env python3
"""Turn a generated 2x2 / 1x4 sprite sheet into an aligned animation strip.

GPT-image-2 can paint several consistent poses in one sheet. This script
slices the grid, trims each frame by alpha, normalises scale and baseline,
erodes edge halo, and writes a horizontal WebP strip plus a preview.

Usage:
  python3 tools/sprite_sheet.py --input sheet.png --cols 2 --rows 2 \
      --out web/public/assets/snail-walk.webp --cell 220 --preview /tmp/preview.png
"""
import argparse
from PIL import Image, ImageFilter


def load_rgba(path):
    im = Image.open(path).convert("RGBA")
    alpha = im.getchannel("A").point(lambda v: 0 if v < 8 else v)
    im.putalpha(alpha)
    return im


def despill(im):
    """Erode alpha by one pixel to remove coloured fringe on transparent edges."""
    alpha = im.getchannel("A").filter(ImageFilter.MinFilter(3))
    im.putalpha(alpha)
    return im


def trim(im):
    bbox = im.getchannel("A").getbbox()
    return im.crop(bbox) if bbox else im


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", required=True)
    parser.add_argument("--cols", type=int, default=2)
    parser.add_argument("--rows", type=int, default=2)
    parser.add_argument("--out", required=True)
    parser.add_argument("--cell", type=int, default=220, help="square cell size")
    parser.add_argument("--preview", default="")
    parser.add_argument("--quality", type=int, default=90)
    args = parser.parse_args()

    sheet = load_rgba(args.input)
    w, h = sheet.size
    cell_w, cell_h = w / args.cols, h / args.rows
    frames = []
    for row in range(args.rows):
        for col in range(args.cols):
            box = (
                int(round(col * cell_w)),
                int(round(row * cell_h)),
                int(round((col + 1) * cell_w)),
                int(round((row + 1) * cell_h)),
            )
            frame = despill(trim(sheet.crop(box)))
            scale = (args.cell * 0.92) / max(frame.width, frame.height)
            frame = frame.resize(
                (max(1, round(frame.width * scale)), max(1, round(frame.height * scale))),
                Image.LANCZOS,
            )
            canvas = Image.new("RGBA", (args.cell, args.cell), (0, 0, 0, 0))
            x = (args.cell - frame.width) // 2
            y = args.cell - frame.height - 4
            canvas.alpha_composite(frame, (x, y))
            frames.append(canvas)

    strip = Image.new("RGBA", (args.cell * len(frames), args.cell), (0, 0, 0, 0))
    for index, frame in enumerate(frames):
        strip.alpha_composite(frame, (index * args.cell, 0))
    strip.save(args.out, "WEBP", quality=args.quality, method=6)
    print(f"{args.out} {strip.size} {len(frames)} frames")

    if args.preview:
        bg = Image.new("RGBA", strip.size, (247, 238, 214, 255))
        bg.alpha_composite(strip)
        bg.convert("RGB").save(args.preview, quality=90)
        print(f"preview {args.preview}")


if __name__ == "__main__":
    main()
