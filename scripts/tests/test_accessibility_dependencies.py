"""The accessibility bridge exports trees/events without owning a native adapter."""
import json
from pathlib import Path
import subprocess
import unittest


class AccessibilityDependencies(unittest.TestCase):
    def test_bridge_does_not_link_a_window_adapter(self):
        root = Path(__file__).resolve().parents[2]
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"], cwd=root,
        )
        bridge = next(p for p in json.loads(metadata)["packages"] if p["name"] == "acmeui-accessibility")
        names = {dep["name"] for dep in bridge["dependencies"]}
        self.assertIn("accesskit", names)
        self.assertNotIn("accesskit_winit", names)


if __name__ == "__main__":
    unittest.main()
