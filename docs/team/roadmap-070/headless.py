"""Build the debug Gallery and run the chart regression or CPU preview driver."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import os
import struct
import zlib


def save_png(ppm):
    header, size, peak, pixels = ppm.read_bytes().split(b"\n", 3)
    width, height = map(int, size.split())
    assert (header, peak, len(pixels)) == (b"P6", b"255", 3 * width * height)

    def chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data +
                struct.pack(">I", zlib.crc32(kind + data)))

    stride = 3 * width
    rows = b"".join(b"\0" + pixels[i:i + stride] for i in range(0, len(pixels), stride))
    ppm.with_suffix(".png").write_bytes(
        b"\x89PNG\r\n\x1a\n" +
        chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) +
        chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["charts", "preview", "chart-pixels"])
    mode = parser.parse_args().mode
    here = Path(__file__).resolve().parent
    root = here.parents[2]
    out = root / "target/roadmap-070"
    out.mkdir(parents=True, exist_ok=True)
    build = subprocess.run(
        ["cargo", "build", "--locked", "-p", "acme-ui-gallery", "-p",
         "acme-accessibility", "-p", "acme-render-cpu", "--message-format=json"],
        cwd=root, stdout=subprocess.PIPE, check=True,
    )
    libs, native = {}, set()
    for record in map(json.loads, build.stdout.splitlines()):
        if record["reason"] == "compiler-artifact":
            for path in map(Path, record["filenames"]):
                if path.suffix == ".rlib":
                    libs[record["target"]["name"]] = path
        elif record["reason"] == "build-script-executed":
            native.update(record["linked_paths"])
    flags = ["--edition=2024", "-L", f"dependency={libs['acme_ui'].parent}"]
    for path in sorted(native):
        flags.extend(["-L", path])
    with tempfile.TemporaryDirectory(dir=out) as temp:
        scratch = Path(temp)
        exe = scratch / ("driver.exe" if os.name == "nt" else "driver")
        if mode == "charts":
            source = here / "chart_accessibility.rs"
            flags.append("--test")
            names = ["acme_accessibility", "acme_ui", "acme_theme"]
        else:
            src = scratch / "src"
            shutil.copytree(root / "apps/acme-gallery/src", src)
            source = src / "main.rs"
            app = source.read_text(encoding="utf-8")
            signature = "fn main() -> Result<(), acme_platform::PlatformError>"
            assert app.count(signature) == 1
            driver = (here / "preview_driver.rs").read_text(encoding="utf-8")
            source.write_text(app.replace(signature, "#[allow(dead_code)]\n" +
                              signature.replace("main", "native_main")) + "\n" + driver,
                              encoding="utf-8")
            names = ["acme_core", "acme_layout", "acme_platform", "acme_render_cpu",
                     "acme_render_wgpu", "acme_text", "acme_textinput", "acme_theme",
                     "acme_ui", "acme_widgets"]
        for name in names:
            flags.extend(["--extern", f"{name}={libs[name]}"])
        subprocess.run(["rustc", *flags, source, "-o", exe], cwd=root, check=True)
        subprocess.run([exe, mode] if mode != "charts" else [exe], cwd=out, check=True)
        if mode == "preview":
            for name in ["context-light", "context-child-dark", "dropdown-child-light"]:
                save_png(out / f"{name}.ppm")
        elif mode == "chart-pixels":
            save_png(out / "chart-pie.ppm")
            baseline = here.parent / "roadmap-068/evidence/chart-pie.png"
            assert (out / "chart-pie.png").read_bytes() == baseline.read_bytes(), baseline
            print("960 x 660 Charts Gallery PNG is byte-identical to ROADMAP 068.")


if __name__ == "__main__":
    main()
