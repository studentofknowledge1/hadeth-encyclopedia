"""The program's icon: a rounded square of engraved silver arabesque with an interlace ring, around a blue disc with
«موسوعة طالب الحديث» in silver.

The picture was drawn as a specification sheet: the master on the left, painted "exports" on the right (blurry, not
used), labels and blueprint guide lines on a royal-blue field. From the sheet this script measures the master's rim
against the blue, cuts the rounded square out (the guide lines and the shadow on the blue go, the edge
anti-aliased, the guide lines that cross the master filled in) and writes the 1024 px master, master.png, beside it. From master.png it writes every icon the repo
uses: the six that tauri.conf.json names, the UI's logo.png, the picture at the side of the Windows installer's first
and last page (tauri.windows.conf.json), and Android's.

master.png is committed, so the sheet is needed only to cut the master again:

    .venv/bin/python scripts/icon/make_icon.py                # the icons, from master.png
    .venv/bin/python scripts/icon/make_icon.py --sheet SHEET  # master.png cut again from the sheet, then the icons

Needs `pip install -r scripts/icon/requirements.txt` (Pillow, numpy).
"""

import argparse
import io
import struct
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
MASTER = Path(__file__).resolve().parent / "master.png"
ICONS = ROOT / "app/src-tauri/icons"
LOGO = ROOT / "app/ui/public/logo.png"
SIDEBAR = ROOT / "app/src-tauri/windows/sidebar.bmp"
ANDROID = ROOT / "app/src-tauri/gen/android/app/src/main/res"

SIZE = 1024
# The rim is grey (silver and near-black) and the field blue, its guide lines and the shadow blue too: a pixel's
# R - B tells them apart (field and lines -60..-110, rim -10..0).
EDGE = -40  # the rim's outer edge: where R - B first rises to this from the field
INSIDE = -30  # ...and stays above this for the next px (a guide line does not)
GUIDE = 20  # a guide line across the master: this much lighter (0..255) than the rim on both sides of it
INSET = 2.0  # the cut-out sits this much (sheet px) inside the edge, so no blue is blended into it
# Where the first look starts, in the 2336 x 1752 sheet: on the field, clear of the labels and the exports.
SHEET = (2336, 1752)
START_LEFT, START_RIGHT, START_TOP, START_BOTTOM = 60, 1380, 390, 1560


# ---- the master, cut from the sheet ----


def crossing(line, start, stop):
    """Sub-pixel position where `line` (R - B), walked from `start` towards `stop`, first meets the rim."""
    step = 1 if stop > start else -1
    for i in range(start + step, stop, step):
        ahead = line[i : i + 6] if step > 0 else line[max(i - 5, 0) : i + 1]
        if line[i] >= EDGE and ahead.min() >= INSIDE:
            p, q = line[i - step], line[i]
            return i - step * (q - EDGE) / (q - p) if q != p else float(i)
    return None


def measure(grey):
    """Left, top, right, bottom of the rim and the radius of each corner (tl, tr, br, bl), in sheet px."""
    # A first look along a row and a column through the master, then medians over the straight parts of the sides.
    mid_y, mid_x = (START_TOP + START_BOTTOM) // 2, (START_LEFT + START_RIGHT) // 2
    l0, r0 = crossing(grey[mid_y], START_LEFT, mid_x), crossing(grey[mid_y], START_RIGHT, mid_x)
    t0, b0 = crossing(grey[:, mid_x], START_TOP, mid_y), crossing(grey[:, mid_x], START_BOTTOM, mid_y)
    ys = range(int(t0) + 300, int(b0) - 300, 4)
    xs = range(int(l0) + 300, int(r0) - 300, 4)
    lo, hi = lambda v: int(v) - 40, lambda v: int(v) + 40
    left = np.median([crossing(grey[y], lo(l0), hi(l0)) for y in ys])
    right = np.median([crossing(grey[y], hi(r0), lo(r0)) for y in ys])
    top = np.median([crossing(grey[:, x], lo(t0), hi(t0)) for x in xs])
    bottom = np.median([crossing(grey[:, x], hi(b0), lo(b0)) for x in xs])

    # A corner's circle touches both sides: a rim point (u, v) in from the corner gives r = u + v + sqrt(2uv).
    radii = []
    for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):  # tl, tr, br, bl
        x_edge, y_edge = (left if sx > 0 else right), (top if sy > 0 else bottom)
        est = []
        for d in range(20, 200, 2):
            y = round(y_edge + sy * d)  # along a row, in from the side
            x = crossing(grey[y], int(x_edge) - sx * 40, int(x_edge) + sx * 300)
            x2 = round(x_edge + sx * d)  # along a column, in from the top or bottom
            yy = crossing(grey[:, x2], int(y_edge) - sy * 40, int(y_edge) + sy * 300)
            for u, v in ((None if x is None else sx * (x - x_edge), d), (d, None if yy is None else sy * (yy - y_edge))):
                if u is not None and v is not None and 15 <= min(u, v) and max(u, v) <= 160:
                    est.append(u + v + np.sqrt(2 * u * v))
        radii.append(float(np.median(est)))
    return float(left), float(top), float(right), float(bottom), radii


def rounded_alpha(shape, box, radii, ss=4):
    """Coverage (0..1) of the rounded rectangle `box` with corner `radii`, supersampled `ss`×`ss` a pixel."""
    h, w = shape
    left, top, right, bottom = box
    offs = (np.arange(ss) + 0.5) / ss
    xs = (np.arange(w)[:, None] + offs[None, :]).ravel()
    ys = (np.arange(h)[:, None] + offs[None, :]).ravel()
    X, Y = np.meshgrid(xs, ys)
    inside = (X >= left) & (X <= right) & (Y >= top) & (Y <= bottom)
    cx_mid, cy_mid = (left + right) / 2, (top + bottom) / 2
    for (sx, sy), r in zip(((-1, -1), (1, -1), (1, 1), (-1, 1)), radii):
        cx = left + r if sx < 0 else right - r
        cy = top + r if sy < 0 else bottom - r
        corner = (sx * (X - cx) > 0) & (sy * (Y - cy) > 0) & (sx * (X - cx_mid) > 0) & (sy * (Y - cy_mid) > 0)
        inside &= ~corner | ((X - cx) ** 2 + (Y - cy) ** 2 <= r * r)
    return inside.reshape(h, ss, w, ss).mean(axis=(1, 3))


def guide_lines(grey, axis):
    """The rows (axis 0) or columns (axis 1) a blueprint guide line crosses: thin and much lighter than the rim on both
    sides of it, along most of a rim band (a detail of the pattern is not that long)."""
    g = grey if axis == 0 else grey.T
    found = set()
    for band in (slice(20, 150), slice(SIZE - 150, SIZE - 20)):
        d = g[:, band]
        bump = np.median(d[3:-3] - (d[:-6] + d[6:]) / 2, axis=1)
        found.update(int(i) + 3 for i in np.nonzero(bump > GUIDE)[0])
    return sorted(found)


def without_guides(rgb):
    """The guide lines filled in: each pixel of a line that is lighter than its neighbours across the line becomes
    their blend (a stroke the line crosses is on both sides of it, so it stays)."""
    out = rgb.copy()
    grey = rgb.mean(axis=2)
    for axis in (0, 1):
        lines = guide_lines(grey, axis)
        if not lines:
            continue
        print(f"guide lines filled in: {'rows' if axis == 0 else 'columns'} {lines}")
        a = out if axis == 0 else out.transpose(1, 0, 2)
        for run in np.split(np.array(lines), np.nonzero(np.diff(lines) > 1)[0] + 1):
            lo, hi = run[0] - 2, run[-1] + 2
            for i in range(lo + 1, hi):
                t = (i - lo) / (hi - lo)
                blend = (1 - t) * a[lo] + t * a[hi]
                lighter = a[i].mean(axis=1) > blend.mean(axis=1) + 6
                a[i][lighter] = blend[lighter]
    return out


def cut_master(sheet_path):
    sheet = Image.open(sheet_path).convert("RGB")
    assert sheet.size == SHEET, f"expected the {SHEET[0]} x {SHEET[1]} sheet, got {sheet.size}"
    rgb = np.asarray(sheet, dtype=float)
    left, top, right, bottom, radii = measure(rgb[:, :, 0] - rgb[:, :, 2])
    print(f"rim: x {left:.1f}..{right:.1f}, y {top:.1f}..{bottom:.1f} "
          f"({right - left:.1f} × {bottom - top:.1f}); corner radii {', '.join(f'{r:.1f}' for r in radii)}")

    # A square around the rim (its side the longer one), the rim centred in it.
    side = int(np.ceil(max(right - left, bottom - top))) + 2
    x0 = round((left + right) / 2 - side / 2)
    y0 = round((top + bottom) / 2 - side / 2)
    print(f"crop: ({x0}, {y0}, {x0 + side}, {y0 + side}), {side} px square")
    crop = sheet.crop((x0, y0, x0 + side, y0 + side))
    box = (left - x0 + INSET, top - y0 + INSET, right - x0 - INSET, bottom - y0 - INSET)
    radius = float(np.mean(radii)) - INSET
    alpha = rounded_alpha((side, side), box, [radius] * 4)

    # Lanczos on the colours, the field kept out of them (Pillow premultiplies the alpha); the alpha drawn again
    # at 1024 px, as Lanczos would leave faint rings of it outside the edge.
    rgba = np.dstack([np.asarray(crop), np.round(alpha * 255).astype(np.uint8)])
    master = Image.fromarray(rgba, "RGBA").resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    k = SIZE / side
    alpha = rounded_alpha((SIZE, SIZE), tuple(v * k for v in box), [radius * k] * 4, ss=8)
    master.putalpha(Image.fromarray(np.round(alpha * 255).astype(np.uint8), "L"))
    rgba = np.asarray(master, dtype=float)
    rgba[:, :, :3] = without_guides(rgba[:, :, :3])
    master = Image.fromarray(np.round(rgba).astype(np.uint8), "RGBA")
    master.save(MASTER, optimize=True)
    print(f"wrote {MASTER.relative_to(ROOT)}")


# ---- the icons, from the master ----


def scaled(master, n):
    """The master at n px: Lanczos on the colours (Pillow premultiplies the alpha), the alpha averaged (no rings),
    the small ones sharpened a little."""
    im = master.resize((n, n), Image.Resampling.LANCZOS)
    im.putalpha(master.getchannel("A").resize((n, n), Image.Resampling.BOX))
    if n <= 64:
        percent = 80 if n <= 32 else 50
        bands = im.convert("RGBa").split()
        a = np.asarray(bands[3], dtype=float)
        sharp = [np.minimum(np.asarray(b.filter(ImageFilter.UnsharpMask(0.8, percent, 0)), dtype=float), a)
                 for b in bands[:3]]
        im = Image.fromarray(np.dstack(sharp + [a]).round().astype(np.uint8), "RGBa").convert("RGBA")
    return im


def png_bytes(im):
    out = io.BytesIO()
    im.save(out, "PNG", optimize=True)
    return out.getvalue()


def packbits(data):
    """The run-length coding of the icns 16/32 px bitmaps: 0..127 = that many + 1 bytes follow as they are,
    128..255 = the next byte repeated that many - 125 times."""
    out, i, n = bytearray(), 0, len(data)
    while i < n:
        run = 1
        while i + run < n and run < 130 and data[i + run] == data[i]:
            run += 1
        if run >= 3:
            out += bytes((run + 125, data[i]))
            i += run
            continue
        j = i
        while j < n and j - i < 128 and not (j + 2 < n and data[j] == data[j + 1] == data[j + 2]):
            j += 1
        out += bytes((j - i - 1,)) + data[i:j]
        i = j
    return bytes(out)


def write_icns(path, icon):
    """The same elements, in the same order, as `tauri icon` writes: 16 and 32 px as RLE bitmaps with 8-bit
    masks, the rest as PNG."""
    def bitmap(n):
        rgba = np.asarray(icon(n))
        rgb = b"".join(packbits(rgba[:, :, c].tobytes()) for c in range(3))
        return rgb, rgba[:, :, 3].tobytes()

    is32, s8mk = bitmap(16)
    il32, l8mk = bitmap(32)
    parts = [(b"is32", is32), (b"s8mk", s8mk), (b"ic11", png_bytes(icon(32))), (b"ic13", png_bytes(icon(256))),
             (b"ic08", png_bytes(icon(256))), (b"ic10", png_bytes(icon(1024))), (b"il32", il32), (b"l8mk", l8mk),
             (b"ic12", png_bytes(icon(64))), (b"ic14", png_bytes(icon(512))), (b"ic09", png_bytes(icon(512))),
             (b"ic07", png_bytes(icon(128)))]
    body = b"".join(t + struct.pack(">I", len(d) + 8) + d for t, d in parts)
    path.write_bytes(b"icns" + struct.pack(">I", len(body) + 8) + body)


def write_sidebar(icon):
    """The installer's side picture, 164 x 314 as NSIS has it: the icon on the blue of its disc, which darkens towards the
    foot, and a thin silver line on both edges."""
    w, h = 164, 314
    top, foot = np.array([24, 62, 128]), np.array([7, 18, 42])
    down = np.linspace(0, 1, h)[:, None, None]
    # light from behind the icon, so that its dark rim stands out
    y, x = np.mgrid[0:h, 0:w]
    glow = np.exp(-(((x - w / 2) / 75) ** 2 + ((y - 112) / 85) ** 2))[:, :, None]
    ground = top * (1 - down) + foot * down + glow * np.array([22, 46, 78])
    ground[:, [0, -1]] = (150, 158, 172)
    noise = np.random.default_rng(1).uniform(-0.5, 0.5, ground.shape)  # no bands in the 8-bit gradient
    picture = Image.fromarray(np.clip(np.rint(ground + noise), 0, 255).astype(np.uint8), "RGB")
    side = icon(132)
    picture.paste(side, ((w - 132) // 2, 46), side)
    picture.save(SIDEBAR)


def write_android(icon):
    """Android's: the icon as it is for the versions before 8, and for the others a sheet of 108 dp of which the phone shows
    the 72 in the middle, cut to its own shape (a circle, a rounded square): the icon in them, on the colour of its rim
    (ic_launcher_background.xml)."""
    for density, k in (("mdpi", 1), ("hdpi", 1.5), ("xhdpi", 2), ("xxhdpi", 3), ("xxxhdpi", 4)):
        folder = ANDROID / f"mipmap-{density}"
        folder.mkdir(parents=True, exist_ok=True)
        icon(int(48 * k)).save(folder / "ic_launcher.png", optimize=True)
        side = icon(int(72 * k))
        sheet = Image.new("RGBA", (int(108 * k),) * 2)
        sheet.paste(side, (int(18 * k),) * 2)
        sheet.save(folder / "ic_launcher_foreground.png", optimize=True)


def write_icons():
    master = Image.open(MASTER).convert("RGBA")
    assert master.size == (SIZE, SIZE), master.size
    cache = {}

    def icon(n):
        if n not in cache:
            cache[n] = master.copy() if n == SIZE else scaled(master, n)
        return cache[n]

    for name, n in (("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256), ("icon.png", 512)):
        icon(n).save(ICONS / name, optimize=True)
    ico_sizes = [16, 24, 32, 48, 64, 256]
    icon(256).save(ICONS / "icon.ico", sizes=[(n, n) for n in ico_sizes],
                   append_images=[icon(n) for n in ico_sizes[:-1]])
    write_icns(ICONS / "icon.icns", icon)
    icon(128).save(LOGO, optimize=True)
    write_sidebar(icon)
    write_android(icon)
    for p in sorted(ICONS.iterdir()) + [LOGO, SIDEBAR] + sorted(ANDROID.glob("mipmap-*/*.png")):
        print(f"wrote {p.relative_to(ROOT)} ({p.stat().st_size} bytes)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--sheet", type=Path, help="the specification sheet, to cut master.png from again")
    args = ap.parse_args()
    if args.sheet:
        cut_master(args.sheet)
    write_icons()


if __name__ == "__main__":
    main()
