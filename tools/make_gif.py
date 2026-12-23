#!/usr/bin/env python3
"""Turn frames from `mthreads --record-demo <dir>` into docs/demo.gif.

    cargo run --release -- --record-demo target/demo-frames
    python3 tools/make_gif.py target/demo-frames docs/demo.gif

Needs Pillow (`pip install pillow`). Frames are named frame_NNNNN_sS.png, where
S is the demo step; long steps are thinned out so the GIF stays short.
"""
import re
import sys
from pathlib import Path

from PIL import Image

WIDTH = 960          # README images display at most ~900 px wide
FRAME_MS = 110       # playback speed per kept frame
HOLD_LAST_MS = 2500  # pause on the final frame before looping
MAX_PER_STEP = 28    # keep at most this many frames from any one step
COLORS = 255


def type_colours() -> list[tuple[int, int, int]]:
    """All `[r, g, b]` colours in src/model.rs (entity types and bookmarks)."""
    model = Path(__file__).resolve().parent.parent / "src" / "model.rs"
    found = re.findall(r"\[(\d+),\s*(\d+),\s*(\d+)\]", model.read_text(encoding="utf-8"))
    return sorted({tuple(int(v) for v in c) for c in found})[:64]


def main(src: Path, out: Path) -> None:
    frames = sorted(src.glob("frame_*_s*.png"))
    if not frames:
        sys.exit(f"no frames in {src}")
    by_step: dict[int, list[Path]] = {}
    for f in frames:
        step = int(re.search(r"_s(\d+)\.png$", f.name).group(1))
        by_step.setdefault(step, []).append(f)

    kept: list[Path] = []
    for step in sorted(by_step):
        fs = by_step[step]
        if len(fs) > MAX_PER_STEP:
            fs = [fs[round(i * (len(fs) - 1) / (MAX_PER_STEP - 1))] for i in range(MAX_PER_STEP)]
        kept.extend(fs)

    def load(p: Path) -> Image.Image:
        im = Image.open(p).convert("RGB")
        h = round(im.height * WIDTH / im.width)
        return im.resize((WIDTH, h), Image.LANCZOS)

    images = [load(p) for p in kept]
    # One shared palette (built from a few frames across the demo) avoids flicker between frames.
    # The entity-type colours cover few pixels, so the left palette panel is repeated
    # to make sure every type colour gets its own palette entry.
    sample = images[:: max(1, len(images) // 6)]
    strip = images[-1].crop((0, 0, WIDTH // 6, images[-1].height))
    repeats = 12
    mosaic = Image.new("RGB", (WIDTH, sum(i.height for i in sample) + strip.height * repeats))
    y = 0
    for im in sample:
        mosaic.paste(im, (0, y))
        y += im.height
    for _ in range(repeats):
        for x in range(0, WIDTH, strip.width):
            mosaic.paste(strip, (x, y))
        y += strip.height
    # Reserve exact palette entries for the entity-type and bookmark colours from model.rs.
    exact = type_colours()
    base = mosaic.quantize(colors=COLORS - len(exact), method=Image.Quantize.MEDIANCUT)
    pal = base.getpalette()[: 3 * (COLORS - len(exact))]
    for c in exact:
        pal.extend(c)
    palette = Image.new("P", (1, 1))
    palette.putpalette(pal + [0, 0, 0] * (256 - len(pal) // 3))
    paletted = [im.quantize(palette=palette, dither=Image.Dither.NONE) for im in images]

    durations = [FRAME_MS] * len(paletted)
    durations[-1] = HOLD_LAST_MS
    out.parent.mkdir(parents=True, exist_ok=True)
    paletted[0].save(
        out,
        save_all=True,
        append_images=paletted[1:],
        duration=durations,
        loop=0,
        optimize=True,
        disposal=1,
    )
    print(f"{out}: {len(paletted)} frames, {out.stat().st_size / 1e6:.1f} MB")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(Path(sys.argv[1]), Path(sys.argv[2]))
