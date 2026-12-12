"""Capture the four affected Overlay Gallery canvases at 960 x 620, in both modes."""
from pathlib import Path
import runpy
import sys

here = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
capture = runpy.run_path(str(here.parent / "roadmap-071/preview.py"))["main"]
capture.__globals__.update(
    HERE=here,
    OUT=here.parents[2] / "target/roadmap-073",
    DRIVER=(here / "preview_driver.rs").read_text(encoding="utf-8"),
)
if __name__ == "__main__":
    capture()
