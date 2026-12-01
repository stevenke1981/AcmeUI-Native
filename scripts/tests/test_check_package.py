import importlib.util
import io
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("check_package", Path(__file__).resolve().parents[1] / "check_package.py")
CHECK = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECK
SPEC.loader.exec_module(CHECK)

FILES = ("LICENSE-MIT", "LICENSE-APACHE")


class LicenceRuleTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)
        self.crate = self.root / "crates" / "acme-fake"
        self.crate.mkdir(parents=True)
        for name in FILES:
            (self.root / name).write_bytes(b"licence text " + name.encode() + b"\r\n")

    def copy_all(self):
        for name in FILES:
            (self.crate / name).write_bytes((self.root / name).read_bytes())

    def check(self, packaged):
        return CHECK.license_problems("acme-fake", self.crate, self.root, packaged)

    def test_identical_and_packaged_passes(self):
        self.copy_all()
        self.assertEqual(self.check(set(FILES) | {"Cargo.toml"}), [])

    def test_missing_file_names_crate_and_file(self):
        self.copy_all()
        (self.crate / "LICENSE-APACHE").unlink()
        problems = self.check(None)
        self.assertEqual(len(problems), 1)
        self.assertIn("acme-fake", problems[0])
        self.assertIn("LICENSE-APACHE is missing", problems[0])

    def test_differing_bytes_fail(self):
        self.copy_all()
        (self.crate / "LICENSE-MIT").write_bytes(b"drifted")
        problems = self.check(set(FILES))
        self.assertEqual(len(problems), 1)
        self.assertIn("LICENSE-MIT differs from the root copy", problems[0])

    def test_line_ending_difference_is_drift(self):
        self.copy_all()
        data = (self.root / "LICENSE-MIT").read_bytes().replace(b"\r\n", b"\n")
        (self.crate / "LICENSE-MIT").write_bytes(data)
        self.assertEqual(len(self.check(None)), 1)

    def test_file_absent_from_package_list_fails(self):
        self.copy_all()
        problems = self.check({"LICENSE-MIT", "Cargo.toml"})
        self.assertEqual(len(problems), 1)
        self.assertIn("LICENSE-APACHE is absent from the packaged", problems[0])

    def test_crate_file_names_strips_prefix(self):
        path = self.root / "acme-fake-0.1.0.crate"
        with tarfile.open(path, "w:gz") as archive:
            data = b"x"
            info = tarfile.TarInfo("acme-fake-0.1.0/LICENSE-MIT")
            info.size = len(data)
            archive.addfile(info, io.BytesIO(data))
        self.assertEqual(CHECK.crate_file_names(path), {"LICENSE-MIT"})


if __name__ == "__main__":
    unittest.main()
