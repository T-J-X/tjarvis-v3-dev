"""Exercise a redirected installer copy with shell stubs and dummy units only."""

import re
import subprocess
import tempfile
import unittest
from pathlib import Path


INSTALLER = Path(__file__).resolve().parents[1] / "deploy/systemd/system/install-root-services.sh"
UNITS = ("tjarvisd.service", "tjarvis-admin-next.service")
STUBS = """
record() { local IFS='|'; echo "call $*"; [[ "$*" != "$FAIL_CALL" ]]; }
install() { record install "$@"; }
systemctl() { record systemctl "$@"; }
"""


class InstallerTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.work = Path(folder.name)
        self.source = self.work / "source/deploy/systemd/system"
        self.target = self.work / "target"
        self.source.mkdir(parents=True)
        self.target.mkdir()
        for name in (*UNITS, "unrelated.service"):
            (self.source / name).write_text("[Unit]\nDescription=Fixture\n")

        script = INSTALLER.read_text()
        self.assertNotRegex(script, r"\b(?:fuser|kill|pkill|killall)\b")
        for key, directory in [("ROOT_DIR", "source"), ("target_dir", "target")]:
            script, count = re.subn(rf"^{key}=.*$", f"{key}=./{directory}", script, flags=re.M)
            self.assertEqual(count, 1)
        self.assertNotIn("/etc/", script)
        self.assertNotIn("/home/", script)
        self.assertEqual(script.count("$EUID"), 1)
        self.script = script.replace("$EUID", "$FIXTURE_UID")

    def simulate(self, uid=0, missing_tool=None, fail=()):
        # No inherited environment, real unit paths or host commands on PATH.
        stubs = STUBS + (f"unset -f {missing_tool}\n" if missing_tool else "")
        result = subprocess.run(
            ["/bin/bash", "--noprofile", "--norc"],
            input=stubs + self.script, text=True, capture_output=True, cwd=self.work,
            env={"PATH": "./empty", "FIXTURE_UID": str(uid), "FAIL_CALL": "|".join(fail)},
            timeout=5,
        )
        calls = [tuple(line[5:].split("|")) for line in result.stdout.splitlines() if line.startswith("call ")]
        return result.returncode, calls

    def test_permissions_and_tools_checked_before_changes(self):
        self.assertEqual(self.simulate(uid=1000), (1, []))
        for tool in ("install", "systemctl"):
            with self.subTest(missing=tool):
                self.assertEqual(self.simulate(missing_tool=tool), (1, []))

    def test_invalid_second_unit_prevents_first_install(self):
        unit = self.source / UNITS[1]
        unit.unlink()
        self.assertEqual(self.simulate(), (1, []))
        unit.touch()
        self.assertEqual(self.simulate(), (1, []))
        unit.unlink()
        unit.symlink_to(UNITS[0])
        self.assertEqual(self.simulate(), (1, []))

    def test_linked_or_non_file_destination_is_not_replaced(self):
        unit = self.target / UNITS[1]
        unit.symlink_to("missing")
        self.assertEqual(self.simulate(), (1, []))
        unit.unlink()
        unit.mkdir()
        self.assertEqual(self.simulate(), (1, []))

    def test_only_named_units_and_stop_on_every_error(self):
        (self.target / UNITS[0]).write_text("Previous fixture unit\n")
        expected = [
            *(("install", "-m", "0644", f"./source/deploy/systemd/system/{name}", f"./target/{name}")
              for name in UNITS),
            ("systemctl", "enable", "--no-reload", *UNITS),
            ("systemctl", "daemon-reload"),
            ("systemctl", "restart", *UNITS),
            *(("systemctl", "is-active", "--quiet", name) for name in UNITS),
        ]
        self.assertEqual(self.simulate(), (0, expected))
        for index, call in enumerate(expected):
            with self.subTest(failure=call):
                self.assertEqual(self.simulate(fail=call), (1, expected[: index + 1]))


if __name__ == "__main__":
    unittest.main()
