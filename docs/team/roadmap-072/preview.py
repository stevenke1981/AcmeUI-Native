"""Capture the four Charts sections from real scrolled Overlay Gallery CPU frames."""
from pathlib import Path
import importlib.util
import sys

HERE = Path(__file__).resolve().parent

# Reuse the debug Gallery/CPU capture harness from 071. Its driver runs in a
# scratch copy of the Gallery source and returns packed RGB crops for Pillow.
spec = importlib.util.spec_from_file_location("gallery_capture", HERE.parent / "roadmap-071/preview.py")
capture = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(capture)
capture.HERE = HERE
capture.OUT = capture.ROOT / "target/roadmap-072"
capture.DRIVER = (HERE / "preview_driver.rs").read_text(encoding="utf-8")

if __name__ == "__main__":
    capture.main()
