"""Generate acme-widgets' Lucide icon geometry from the vendored SVGs.

Reads crates/acme-widgets/assets/lucide/*.svg (Lucide, ISC licence; see the
LICENSE file there) and writes crates/acme-widgets/src/foundations/lucide.rs:
one static shape list per icon, in Lucide's 24 x 24 view box. Paths are
flattened to polylines (arcs within a 0.05-unit chord tolerance), circles stay
rings, and rounded rectangles become closed polylines.

Usage: python scripts/gen_lucide_icons.py [--check]
"""

import math
import pathlib
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

ROOT = pathlib.Path(__file__).resolve().parent.parent
SVG_DIR = ROOT / "crates" / "acme-widgets" / "assets" / "lucide"
OUT = ROOT / "crates" / "acme-widgets" / "src" / "foundations" / "lucide.rs"
LUCIDE_VERSION = "1.91.0"
TOLERANCE = 0.05

# IconName variant -> Lucide icon file.
ICONS = [
    ("Check", "check"),
    ("Close", "x"),
    ("Menu", "menu"),
    ("ChevronDown", "chevron-down"),
    ("ChevronLeft", "chevron-left"),
    ("ChevronRight", "chevron-right"),
    ("Info", "info"),
    ("Warning", "triangle-exclamation-point"),
    ("Error", "circle-x"),
    ("Success", "circle-check"),
    ("Search", "search"),
    ("Plus", "plus"),
    ("Minus", "minus"),
    ("Settings", "settings"),
    ("User", "user"),
    ("Eye", "eye"),
    ("EyeOff", "eye-off"),
    ("Star", "star"),
    ("Folder", "folder"),
    ("Clock", "clock"),
    ("ArrowUp", "arrow-up"),
    ("ArrowDown", "arrow-down"),
    ("Calendar", "calendar"),
    ("Filter", "funnel"),
    ("Save", "save"),
    ("Edit", "pencil"),
    ("Share", "share-2"),
    ("Home", "house"),
    ("Delete", "trash"),
    ("ChevronUp", "chevron-up"),
    ("Maximize", "square"),
    ("MoreHorizontal", "ellipsis"),
    ("MoreVertical", "ellipsis-vertical"),
    ("Refresh", "refresh-cw"),
    ("Image", "image"),
]

NUMBER = re.compile(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")


def arc_points(x0, y0, rx, ry, phi_deg, large, sweep, x1, y1):
    """SVG endpoint arc to points after the start (F.6 of the SVG spec)."""
    if rx == 0 or ry == 0 or (x0 == x1 and y0 == y1):
        return [(x1, y1)]
    phi = math.radians(phi_deg)
    cos_p, sin_p = math.cos(phi), math.sin(phi)
    dx, dy = (x0 - x1) / 2, (y0 - y1) / 2
    x1p = cos_p * dx + sin_p * dy
    y1p = -sin_p * dx + cos_p * dy
    rx, ry = abs(rx), abs(ry)
    lam = (x1p / rx) ** 2 + (y1p / ry) ** 2
    if lam > 1:
        rx, ry = rx * math.sqrt(lam), ry * math.sqrt(lam)
    num = rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p
    den = rx * rx * y1p * y1p + ry * ry * x1p * x1p
    coef = math.sqrt(max(0.0, num / den)) if den else 0.0
    if large == sweep:
        coef = -coef
    cxp, cyp = coef * rx * y1p / ry, -coef * ry * x1p / rx
    cx = cos_p * cxp - sin_p * cyp + (x0 + x1) / 2
    cy = sin_p * cxp + cos_p * cyp + (y0 + y1) / 2

    def angle(ux, uy, vx, vy):
        a = math.atan2(ux * vy - uy * vx, ux * vx + uy * vy)
        return a

    t1 = angle(1, 0, (x1p - cxp) / rx, (y1p - cyp) / ry)
    dt = angle((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry)
    if not sweep and dt > 0:
        dt -= 2 * math.pi
    elif sweep and dt < 0:
        dt += 2 * math.pi
    r = max(rx, ry)
    step = 2 * math.acos(max(-1.0, 1 - TOLERANCE / r)) if r > TOLERANCE else math.pi
    n = max(1, min(32, math.ceil(abs(dt) / step)))
    points = []
    for i in range(1, n + 1):
        t = t1 + dt * i / n
        ex, ey = rx * math.cos(t), ry * math.sin(t)
        points.append((cos_p * ex - sin_p * ey + cx, sin_p * ex + cos_p * ey + cy))
    points[-1] = (x1, y1)
    return points


def parse_path(d):
    """Return [(points, closed)] for one path's subpaths."""
    tokens = re.findall(r"[MmLlHhVvAaZz]|" + NUMBER.pattern, d)
    i, cmd = 0, None
    x = y = sx = sy = 0.0
    subpaths, current = [], []

    def num():
        nonlocal i
        value = float(tokens[i])
        i += 1
        return value

    def flush(closed):
        nonlocal current
        if len(current) >= 2 or (closed and current):
            subpaths.append((current, closed))
        current = []

    while i < len(tokens):
        if re.fullmatch(r"[A-Za-z]", tokens[i]):
            cmd = tokens[i]
            i += 1
            if cmd in "Zz":
                if current and current[0] == current[-1] and len(current) > 2:
                    current.pop()
                flush(True)
                x, y = sx, sy
                continue
        rel = cmd.islower()
        c = cmd.upper()
        if c == "M":
            flush(False)
            nx, ny = num(), num()
            x, y = (x + nx, y + ny) if rel else (nx, ny)
            sx, sy = x, y
            current = [(x, y)]
            cmd = "l" if rel else "L"
        elif c == "L":
            nx, ny = num(), num()
            x, y = (x + nx, y + ny) if rel else (nx, ny)
            current.append((x, y))
        elif c == "H":
            nx = num()
            x = x + nx if rel else nx
            current.append((x, y))
        elif c == "V":
            ny = num()
            y = y + ny if rel else ny
            current.append((x, y))
        elif c == "A":
            rx, ry, phi, large, sweep, nx, ny = (num() for _ in range(7))
            ex, ey = (x + nx, y + ny) if rel else (nx, ny)
            current.extend(arc_points(x, y, rx, ry, phi, int(large), int(sweep), ex, ey))
            x, y = ex, ey
        else:
            raise SystemExit(f"unsupported path command {cmd!r} in {d!r}")
    flush(False)
    return subpaths


def rounded_rect(x, y, w, h, r):
    if r <= 0:
        return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
    pts = [(x + r, y), (x + w - r, y)]
    pts += arc_points(x + w - r, y, r, r, 0, 0, 1, x + w, y + r)
    pts.append((x + w, y + h - r))
    pts += arc_points(x + w, y + h - r, r, r, 0, 0, 1, x + w - r, y + h)
    pts.append((x + r, y + h))
    pts += arc_points(x + r, y + h, r, r, 0, 0, 1, x, y + h - r)
    pts.append((x, y + r))
    pts += arc_points(x, y + r, r, r, 0, 0, 1, x + r, y)
    pts.pop()  # back at the start
    return pts


def shapes_of(svg_path):
    shapes = []
    for el in ET.parse(svg_path).getroot():
        tag = el.tag.split("}")[-1]
        a = el.attrib
        if tag == "path":
            for points, closed in parse_path(a["d"]):
                shapes.append(("Closed" if closed else "Line", points))
        elif tag == "circle":
            shapes.append(("Ring", (float(a["cx"]), float(a["cy"]), float(a["r"]))))
        elif tag == "line":
            shapes.append(("Line", [(float(a["x1"]), float(a["y1"])), (float(a["x2"]), float(a["y2"]))]))
        elif tag == "rect":
            pts = rounded_rect(
                float(a["x"]), float(a["y"]), float(a["width"]), float(a["height"]),
                float(a.get("rx", 0)),
            )
            shapes.append(("Closed", pts))
        else:
            raise SystemExit(f"unsupported element {tag} in {svg_path.name}")
    return shapes


def f(v):
    text = f"{round(v, 3):.3f}".rstrip("0")
    return text + "0" if text.endswith(".") else text


def render():
    out = [
        "//! Lucide icon geometry, generated by `scripts/gen_lucide_icons.py` from",
        f"//! Lucide {LUCIDE_VERSION} (`assets/lucide/*.svg`). Do not edit by hand.",
        "//!",
        "//! Lucide is ISC licensed; icons derived from Feather are MIT licensed.",
        "//! The full notice is `crates/acme-widgets/assets/lucide/LICENSE`.",
        "",
        "use super::vector_icon::{IconName, IconShape};",
        "",
        "/// The Lucide shapes of `name`, in a 24 x 24 view box with a 2-unit stroke.",
        "pub(crate) fn shapes(name: IconName) -> &'static [IconShape] {",
        "    match name {",
    ]
    for variant, _ in ICONS:
        out.append(f"        IconName::{variant} => {variant.upper()},")
    out += ["    }", "}", ""]
    for variant, file in ICONS:
        out.append(f"/// Lucide `{file}`.")
        out.append(f"const {variant.upper()}: &[IconShape] = &[")
        for kind, data in shapes_of(SVG_DIR / f"{file}.svg"):
            if kind == "Ring":
                cx, cy, r = data
                out.append(f"    IconShape::Ring {{ center: [{f(cx)}, {f(cy)}], radius: {f(r)} }},")
            else:
                pts = ", ".join(f"[{f(px)}, {f(py)}]" for px, py in data)
                out.append(f"    IconShape::{kind}(&[{pts}]),")
        out.append("];")
        out.append("")
    return "\n".join(out)


def rustfmt(text):
    done = subprocess.run(
        ["rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=text, capture_output=True, text=True, encoding="utf-8", check=True,
    )
    return done.stdout.replace("\r\n", "\n")


def main():
    text = rustfmt(render())
    if "--check" in sys.argv:
        if OUT.read_text(encoding="utf-8").replace("\r\n", "\n") != text:
            raise SystemExit(f"{OUT} is stale; run scripts/gen_lucide_icons.py")
        print("lucide.rs is up to date")
        return
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {OUT} ({len(ICONS)} icons)")


if __name__ == "__main__":
    main()
