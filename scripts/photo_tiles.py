"""Prepare a full resolution photo for the site.

    python scripts/photo_tiles.py path/to/photo.jpg public/photos/name

Writes name-800, name-1600 and name-2800 for the pages, and name/2/x_y.avif and
name/1/x_y.avif for the viewer: 1024 pixel tiles at half and at full size.
Everything is converted to sRGB and written without the camera's metadata.
The size it prints goes in the photo's entry in app/src/pictures.rs.

Needs Pillow 11.3 or newer.
"""

import io
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageCms, ImageOps

TILE = 1024
Image.MAX_IMAGE_PIXELS = None


def load(path):
    image = Image.open(path)
    profile = image.info.get("icc_profile")
    image = ImageOps.exif_transpose(image).convert("RGB")
    if profile:
        source = ImageCms.ImageCmsProfile(io.BytesIO(profile))
        image = ImageCms.profileToProfile(image, source, ImageCms.createProfile("sRGB"))
    clean = Image.new("RGB", image.size)
    clean.paste(image)
    return clean


def export(image, out, quality=60):
    out = Path(out)
    for width in (800, 1600, 2800):
        size = (width, round(width * image.height / image.width))
        image.resize(size, Image.LANCZOS).save(f"{out}-{width}.avif", quality=quality, speed=4)

    def tile(job):
        step, x, y = job
        span = TILE * step
        box = (x * span, y * span, min((x + 1) * span, image.width), min((y + 1) * span, image.height))
        part = image.crop(box)
        if step > 1:
            size = [max(1, -(-side // step)) for side in part.size]
            part = part.resize(size, Image.LANCZOS)
        part.save(out / str(step) / f"{x}_{y}.avif", quality=quality, speed=4)

    jobs = []
    for step in (2, 1):
        (out / str(step)).mkdir(parents=True, exist_ok=True)
        span = TILE * step
        jobs += [(step, x, y) for y in range(-(-image.height // span)) for x in range(-(-image.width // span))]
    with ThreadPoolExecutor() as pool:
        list(pool.map(tile, jobs))
    size = sum(f.stat().st_size for f in out.rglob("*.avif"))
    print(f"{out.name}: {image.size}, {len(jobs)} tiles, {size / 1e6:.1f} MB")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    export(load(sys.argv[1]), sys.argv[2])
