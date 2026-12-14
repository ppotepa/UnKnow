"""Turns the BMP frames written by `cargo run -p art --example study` into the study PNGs.

Usage: python make_png.py <folder with the BMP files> <output folder>

scene-N.bmp becomes scene-N.png: the 640x480 frame at scale 2 on a black 1920x1080 screen, as the
game would show it full screen on a 1920x1080 monitor (bars at the sides and top).
people-N.bmp becomes people-N.png: the frame at scale 2, cut off below the last drawing.
The palette indexes of the frame are kept as they are (the PNG is palette-indexed too).
"""
import sys
from PIL import Image

src, out = sys.argv[1], sys.argv[2]
for n in (16, 24, 32, 48):
    scene = Image.open(f"{src}/scene-{n}.bmp").resize((1280, 960), Image.NEAREST)
    screen = Image.new("P", (1920, 1080), 0)
    screen.putpalette(scene.getpalette())
    screen.paste(scene, (320, 60))
    screen.save(f"{out}/scene-{n}.png", optimize=True)
    people = Image.open(f"{src}/people-{n}.bmp")
    bottom = max(y for y in range(people.height) if any(people.getpixel((x, y)) != 5 for x in range(people.width)))
    keep = min(people.height, bottom + 6)
    people = people.crop((0, 0, people.width, keep)).resize((1280, 2 * keep), Image.NEAREST)
    people.save(f"{out}/people-{n}.png", optimize=True)
