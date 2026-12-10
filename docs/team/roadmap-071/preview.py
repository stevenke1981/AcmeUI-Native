"""Capture the Overlay status section with the debug CPU renderer. Run from the repo root."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile

from PIL import Image


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = ROOT / "target/roadmap-071"
# Compile a scratch entry point alongside the unmodified Gallery modules.
# This uses the production frame and font atlas without opening a native window.
DRIVER = r"""
fn main() {
    const W: u32 = 920;
    const H: u32 = 540;
    for pack in ["windows11", "gruvbox"] {
        for dark in [false, true] {
            let mut g = Gallery::new();
            g.selected_category = 4;
            g.theme_pack = pack.into();
            g.dark = dark;
            let mut cpu = acme_render_cpu::CpuRenderer::new(W, H, 1.).unwrap();
            let frame = || FrameContext { window: WindowId(1), logical_width: W as f32,
                logical_height: H as f32, scale_factor: 1. };
            cpu.render_scene(&g.frame(frame())).unwrap();
            g.scroll = g.max_scroll;
            let scene = g.frame(frame());
            cpu.render_scene(&scene).unwrap();
            let fill = theme_color(g.current_theme().colors.success_soft);
            let badge = scene.commands().iter().rev().find_map(|cmd| match cmd {
                DrawCommand::Quad(q) if q.color == fill => Some(q.rect),
                _ => None,
            }).expect("visible success badge");
            let x = badge.origin.x.get() as u32 - 16;
            let y = badge.origin.y.get() as u32 - 46;
            let width = 376;
            let height = (H-y).min(132);
            assert!(x+width <= W && height >= 110);
            let mut rgb = Vec::with_capacity((width*height*3) as usize);
            for row in y..y+height {
                for &p in &cpu.pixels()[(row*W+x) as usize..(row*W+x+width) as usize] {
                    rgb.extend_from_slice(&[(p>>16) as u8, (p>>8) as u8, p as u8]);
                }
            }
            let mode = if dark {"dark"} else {"light"};
            let name = format!("{pack}-{mode}");
            std::fs::write(format!("{name}.rgb"), rgb).unwrap();
            println!("{name} {width} {height}");
        }
    }
}
"""


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    evidence = HERE / "evidence"
    evidence.mkdir(exist_ok=True)
    build = subprocess.check_output(
        ["cargo", "build", "--locked", "-p", "acme-ui-gallery", "-p", "acme-render-cpu",
         "--message-format=json"], cwd=ROOT)
    libs, native = {}, set()
    for record in map(json.loads, build.splitlines()):
        if record["reason"] == "compiler-artifact":
            for path in map(Path, record["filenames"]):
                if path.suffix == ".rlib":
                    libs[record["target"]["name"]] = path
        elif record["reason"] == "build-script-executed":
            native.update(record["linked_paths"])
    with tempfile.TemporaryDirectory(dir=OUT) as temp:
        scratch = Path(temp)
        src = scratch / "src"
        shutil.copytree(ROOT / "apps/acme-gallery/src", src)
        source = src / "main.rs"
        app = source.read_text(encoding="utf-8")
        entry = "fn main() -> Result<(), acme_platform::PlatformError>"
        assert app.count(entry) == 1
        source.write_text(app.replace(entry, "#[allow(dead_code)]\n" + entry.replace("main", "native_main"))
                          + "\n" + DRIVER, encoding="utf-8")
        exe = scratch / ("preview.exe" if os.name == "nt" else "preview")
        flags = ["--edition=2024", "-L", f"dependency={libs['acme_ui'].parent}"]
        for path in sorted(native):
            flags.extend(["-L", path])
        for name in ("core", "layout", "platform", "render_cpu", "render_wgpu", "text",
                     "textinput", "theme", "ui", "widgets"):
            crate = "acme_" + name
            flags.extend(["--extern", f"{crate}={libs[crate]}"])
        subprocess.run(["rustc", *flags, source, "-o", exe], cwd=ROOT, check=True)
        for sample in subprocess.check_output([exe], cwd=scratch, text=True).splitlines():
            name, w, h = sample.split()
            pixels = (scratch / (name + ".rgb")).read_bytes()
            Image.frombytes("RGB", (int(w), int(h)), pixels).save(evidence / (name + ".png"))
            print(f"{name}.png {w}x{h}")


if __name__ == "__main__":
    main()
