"""Offline regression tests for the Quiet release and About checks."""
from pathlib import Path
import os
import hashlib
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


HELPER = Path(__file__).resolve().with_name("quiet-release.py")
MARKER = Path("scripts/scratch/quiet-main.txt")


class Release(unittest.TestCase):
    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, env=self.env, text=True).strip()

    def commit(self, message):
        self.git("add", ".")
        self.git("commit", "-qm", message)
        return self.git("rev-parse", "HEAD")

    def versions(self, v):
        lock = ""
        for folder, name in [(".", "quiet_md"), ("crates/core", "fdl_core"), ("crates/cli", "quiet_cli")]:
            path = self.root / folder / "Cargo.toml"
            path.parent.mkdir(parents=True, exist_ok=True)
            fields = f'name = "{name}"\nversion = "{v}"\n'
            path.write_text("[package]\n" + fields)
            lock += "[[package]]\n" + fields
        (self.root / "Cargo.lock").write_text(lock)
        installer = self.root / "packaging/windows/quiet-md.iss"
        installer.parent.mkdir(parents=True, exist_ok=True)
        installer.write_text(f'  #define AppVersion "{v}"\n')

    def run_helper(self, main, *args, error=None):
        result = subprocess.run([sys.executable, HELPER, main, "v0.2.18", *args],
                                cwd=self.root, env=self.env, capture_output=True, text=True)
        if error:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(error, result.stderr)
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", LC_ALL="C")
        self.git("init", "-q", "-b", "main")
        for key, value in [("user.name", "Test"), ("user.email", "test@example.org"),
                           ("commit.gpgsign", "false"), ("core.hooksPath", os.devnull)]:
            self.git("config", key, value)
        self.git("remote", "add", "upstream", ".")
        self.versions("0.2.16")
        self.base = self.commit("fork point")
        self.git("switch", "-qc", "release")
        (self.root / "fix").write_text("required\n")
        self.versions("0.2.18")
        self.commit("release fix and bump")
        self.git("tag", "v0.2.18")
        self.git("switch", "-q", "main")
        (self.root / "fix").write_text("required\n")
        self.exact = self.commit("same fix on main")
        (self.root / "later").write_text("keep\n")
        self.main = self.commit("later work")
        self.git("update-ref", "refs/remotes/upstream/main", self.main)

    def test_release_and_later_main(self):
        self.run_helper(self.exact)
        self.run_helper(self.main)
        self.run_helper(self.base, error="unintegrated release changes")
        self.run_helper(self.main, "--apply", error="dedicated sync")
        self.git("switch", "-qc", "sync/quiet-test")
        self.versions("0.2.17")
        (self.root / MARKER).parent.mkdir(parents=True)
        (self.root / MARKER).write_text(self.main + "\n")
        self.commit("Scratch already has an intermediate version")
        self.run_helper(self.main, "--verify", "HEAD", error="expected one")
        self.run_helper(self.main, "--apply")
        self.assertEqual(len(self.git("diff", "--cached", "--name-only").splitlines()), 5)
        self.run_helper(self.main, "--apply")
        self.commit("verified bump")
        self.assertIn("0 behind", self.run_helper(self.main, "--verify", "HEAD"))
        (self.root / MARKER).write_text(self.base + "\n")
        self.commit("stale marker")
        self.run_helper(self.main, "--verify", "HEAD", error="recorded Quiet main")
        squash = self.git("commit-tree", "HEAD^{tree}", "-p", self.base, "-m", "same tree, lost history")
        self.run_helper(self.main, "--verify", squash, error="missing Quiet history")

    def test_adjacent_main_edit_and_shared_release_insertion(self):
        self.git("switch", "-qc", "ancestor", self.base)
        path = self.root / "board"
        path.write_text("save\nend\n")
        ancestor = self.commit("old board writer")
        self.versions("0.2.18")
        path.write_text("relocate\nsave\nend\n")
        self.commit("release adds relocation")
        self.git("tag", "-f", "v0.2.18")
        self.git("switch", "-qc", "next", ancestor)
        path.write_text("relocate\nsave with inline images\nend\n")
        main = self.commit("same relocation plus newer writer")
        self.git("update-ref", "refs/remotes/upstream/main", main)
        self.run_helper(main)
        self.git("switch", "-q", "--detach", "v0.2.18")
        path.write_text("relocate\nsave differently\nend\n")
        self.commit("release-only writer")
        self.git("tag", "-f", "v0.2.18")
        self.run_helper(main, error="unresolved release conflict")

    def test_unexpected_manifest_and_dirty_file(self):
        self.git("switch", "-qc", "sync/quiet-test")
        with (self.root / "Cargo.toml").open("a") as f:
            f.write("# local edit\n")
        self.run_helper(self.main, "--apply", error="does not match index")
        self.assertEqual(self.git("diff", "--cached", "--name-only"), "")
        self.git("switch", "-q", "release", "--discard-changes")
        with (self.root / "Cargo.toml").open("a") as f:
            f.write("[dependencies]\n")
        self.commit("release-only dependency change")
        self.git("tag", "-f", "v0.2.18")
        self.run_helper(self.main, error="unexpected release changes")

    def test_review_is_bound_to_exact_conflict_and_release(self):
        helper = runpy.run_path(str(HELPER))
        path = self.root / "fix"
        path.write_text("extended fix\n")
        main = self.commit("extended fix")
        # Use commits sharing 'required' as their base.
        self.git("switch", "-qc", "other", self.exact)
        path.write_text("release edit\n")
        tag = self.commit("reviewed edit")
        def check(head, ref):
            tree = subprocess.run(["git", "-c", "merge.conflictStyle=zdiff3", "merge-tree", "--write-tree", head, ref],
                                  cwd=self.root, env=self.env, capture_output=True, text=True).stdout.splitlines()[0]
            return helper["verified_release_hunks"](head, ref, tree, "fix")
        self.addCleanup(os.chdir, Path.cwd())
        os.chdir(self.root)
        with patch.dict(os.environ, self.env, clear=True):
            self.assertFalse(check(main, tag))
            helper["REVIEWED_HUNKS"][tag] = {"fix": hashlib.sha256(b"extended fix\n\0required\n\0release edit\n").hexdigest()}
            self.assertTrue(check(main, tag))
            self.assertFalse(check(main, self.git("commit-tree", "HEAD^{tree}", "-p", self.exact, "-m", "new tag")))
            self.git("switch", "-q", "main")
            path.write_text("changed again\n")
            self.assertFalse(check(self.commit("changed hunk"), tag))


if __name__ == "__main__":
    unittest.main()
