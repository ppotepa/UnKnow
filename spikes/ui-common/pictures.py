"""Makes the pictures of docs/ui-study.md from the three prototypes.

Usage: python -I pictures.py <ui-pane.exe> <ui-egui.exe> <ui-blocks.exe> <work folder> <docs/ui-study folder>

Runs every screen twice and reports whether the two pictures are identical, converts the BMP
frames to PNG (palette-indexed PNGs keep the indexes), and assembles side-by-side comparisons
with the "before" pictures already in <docs>/before.
"""
import os
import subprocess
import sys

from PIL import Image, ImageDraw

pane, egui, blocks, work, docs = sys.argv[1:6]

# The same scripted input for every route: a pointer resting on a row, keys moving the cursor.
RUNS = {
    "pane": [
        ("book", "--keys", "Move:300:150"),
        ("shop", "--keys", "Down:5,Move:300:300"),
        ("board", "--keys", "Click:340:98,Move:200:200"),
        ("board-drag", "--screen", "board", "--keys", "Press:420:228,Move:440:300,Move:460:330,Release:460:330,Move:200:200"),
        ("book-people", "--screen", "book", "--keys", "Right:4,Move:300:120"),
        ("book-journal", "--screen", "book", "--keys", "Right:3"),
        ("book-960x540", "--screen", "book", "--keys", "Move:300:150", "--size", "960x540"),
        ("shop-640x360", "--screen", "shop", "--keys", "Down:5,Move:300:300", "--size", "640x360"),
        ("book-seed5-dusk", "--screen", "book", "--keys", "Move:300:150", "--seed", "5", "--palette", "1"),
        ("board-seed9-mono", "--screen", "board", "--keys", "Click:340:98,Move:200:200", "--seed", "9", "--palette", "2"),
        ("shop-seed3-night", "--screen", "shop", "--keys", "Down:5,Move:300:300", "--seed", "3", "--palette", "3"),
    ],
    "egui": [
        ("book", "--keys", "Move:255:190"),
        ("shop", "--keys", "Down:5,Move:200:285"),
        ("board", "--keys", "Right:3,Move:200:160"),
    ],
    "blocks": [
        ("book", "--keys", "Move:300:150"),
        ("shop", "--keys", "Down:5,Move:300:330"),
        ("board", "--keys", "Right:3,Move:200:200"),
        ("book-960x540", "--screen", "book", "--keys", "Move:300:150", "--size", "960x540"),
    ],
}
EXE = {"pane": pane, "egui": egui, "blocks": blocks}


def run(route, spec, path):
    name, rest = spec[0], list(spec[1:])
    if "--screen" not in rest:
        rest = ["--screen", name] + rest
    out = subprocess.run([EXE[route]] + rest + ["--shot", path], capture_output=True, text=True, check=True)
    return out.stdout.strip()


for route, specs in RUNS.items():
    folder = os.path.join(docs, "after-" + route)
    os.makedirs(folder, exist_ok=True)
    os.makedirs(os.path.join(work, route), exist_ok=True)
    for spec in specs:
        a = os.path.join(work, route, spec[0] + ".bmp")
        b = os.path.join(work, route, spec[0] + "-again.bmp")
        ha, hb = run(route, spec, a), run(route, spec, b)
        same = open(a, "rb").read() == open(b, "rb").read()
        print(route, spec[0], "identical" if same else "DIFFERENT", ha.split(" ", 1)[1])
        Image.open(a).save(os.path.join(folder, spec[0] + ".png"), optimize=True)
        rgb = a[:-4] + ".rgb.bmp"
        if os.path.exists(rgb):
            Image.open(rgb).save(os.path.join(folder, spec[0] + "-rgba.png"), optimize=True)


def label(img, text):
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, 8 * len(text) + 8, 14], fill=(0, 0, 0))
    d.text((4, 2), text, fill=(255, 255, 255))


for screen in ("book", "shop", "board"):
    grid = Image.new("RGB", (1280, 960))
    tiles = [
        ("before (the game now)", os.path.join(docs, "before", screen + ".png")),
        ("C: pane, own crate", os.path.join(docs, "after-pane", screen + ".png")),
        ("A: egui + software backend, fitted to palette", os.path.join(docs, "after-egui", screen + ".png")),
        ("B: taffy + tiny-skia, fitted to palette", os.path.join(docs, "after-blocks", screen + ".png")),
    ]
    for i, (name, path) in enumerate(tiles):
        im = Image.open(path).convert("RGB")
        label(im, name)
        grid.paste(im, ((i % 2) * 640, (i // 2) * 480))
    grid.save(os.path.join(docs, "compare-" + screen + ".png"), optimize=True)

# What the palette does to anti-aliased output: the same crop before and after fitting, at 4x.
for route, box in (("egui", (225, 120, 425, 225)), ("blocks", (30, 45, 230, 100))):
    a = Image.open(os.path.join(docs, "after-" + route, "book-rgba.png")).convert("RGB").crop(box)
    b = Image.open(os.path.join(docs, "after-" + route, "book.png")).convert("RGB").crop(box)
    w, h = a.size
    z = Image.new("RGB", (w * 4, h * 8 + 4), (0, 0, 0))
    z.paste(a.resize((w * 4, h * 4), Image.NEAREST), (0, 0))
    z.paste(b.resize((w * 4, h * 4), Image.NEAREST), (0, h * 4 + 4))
    z.save(os.path.join(docs, "palette-fit-" + route + ".png"), optimize=True)
    ca = len(set(a.getdata()))
    cb = len(set(b.getdata()))
    print("palette fit", route, "colours in crop: rgba", ca, "indexed", cb)
