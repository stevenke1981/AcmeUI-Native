"""Run the cross-crate Sidebar test and rasterize the two real Gallery previews."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]


def run(*args, **kwargs):
    return subprocess.run(args, cwd=kwargs.pop("cwd", ROOT), check=True, **kwargs)


def main():
    build = run("cargo", "build", "--locked", "-p", "acme-ui-gallery",
                "-p", "acme-accessibility", "-p", "acme-render-cpu",
                "--message-format=json", stdout=subprocess.PIPE)
    libs = {}
    native = set()
    for line in build.stdout.splitlines():
        record = json.loads(line)
        if record["reason"] == "compiler-artifact":
            for filename in record["filenames"]:
                if filename.endswith(".rlib"):
                    libs[record["target"]["name"]] = Path(filename)
        elif record["reason"] == "build-script-executed":
            native.update(record["linked_paths"])

    deps = libs["acme_ui"].parent
    # Cargo reports plain top-level paths for explicitly requested crates.
    if deps.name != "deps":
        deps = deps / "deps"
    output = deps.parent / "roadmap-067-previews"
    output.mkdir(exist_ok=True)
    common = ["rustc", "--edition=2024", "-L", f"dependency={deps}"]
    for path in sorted(native):
        common.extend(["-L", path])

    def extern(names):
        return [arg for name in names for arg in ("--extern", f"{name}={libs[name]}")]

    with tempfile.TemporaryDirectory(dir=output) as temp:
        scratch = Path(temp)
        exe = scratch / ("check.exe" if os.name == "nt" else "check")
        run(*common, "--test", "crates/acme-ui/src/layout/sidebar_accessibility_tests.rs",
            *extern(["acme_ui", "acme_accessibility"]), "-o", exe)
        run(exe)

        # Compile the Gallery modules with their actual Cargo-resolved dependencies.
        # Only the scratch entry point changes from a window event loop to frame().
        src = scratch / "src"
        shutil.copytree(ROOT / "apps/acme-gallery/src", src)
        entry = src / "main.rs"
        original = entry.read_text(encoding="utf-8")
        signature = "fn main() -> Result<(), acme_platform::PlatformError>"
        if original.count(signature) != 1:
            raise ValueError("Gallery entry point changed; update the headless driver")
        entry.write_text(
            original.replace(signature, "#[allow(dead_code)]\n" + signature.replace("main", "native_main"))
            + "\n" + (HERE / "preview_driver.rs").read_text(encoding="utf-8"),
            encoding="utf-8",
        )
        names = ["acme_core", "acme_layout", "acme_platform", "acme_render_cpu",
                 "acme_render_wgpu", "acme_text", "acme_textinput", "acme_theme",
                 "acme_ui", "acme_widgets"]
        run(*common, entry, *extern(names), "-o", exe)
        run(exe, cwd=output)
    print(f"CPU images: {output / 'context-menu.ppm'}, {output / 'modal.ppm'}")


if __name__ == "__main__":
    main()
