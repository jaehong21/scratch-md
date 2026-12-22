"""Check that a reused quick note appends at the real end of a large Markdown file."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

repo = Path(__file__).resolve().parents[2]
# Cross the 4 MiB threshold with headings after the first 256 KiB so the loader can split the page.
body = ("## Entry\n\n" + "Some text. " * 60 + "Done.\n\n") * 6400 + "Final entry.\n"
steps = """wait 1200
row Start
wait 600
showing Start
key cmd-shift-n
wait 2000
windows 2
window 1
showing Inbox
window 0
key cmd-shift-n
wait 800
windows 2
window 1
showing Inbox
type first
wait 1800
key cmd-w
window 0
wait 800
windows 1
key cmd-shift-n
wait 2000
windows 2
window 1
showing Inbox
type second
wait 1800
window 0
quit
"""
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    source = root / "source"
    (source / ".quiet").mkdir(parents=True)
    (source / ".quiet/preferences.json").write_text(json.dumps({
        "english": True, "quick_note_name": "[Inbox]", "quick_note_reuse": True,
        "quick_hotkey": False, "auto_update": False,
    }))
    (source / "Start.md").write_text("Start here.\n")
    (source / "Inbox.md").write_text(body)
    script = root / "steps.txt"
    script.write_text(steps)
    run = root / "run"
    env = dict(HOME=tmp, QUIET_CLOUD_HOME=str(root / "cloud"),
               FDL_BIN=os.environ.get("FDL_BIN", str(repo / "target/quick/quiet_md")))
    try:
        subprocess.run([sys.executable, repo / "tools/harness/run.py", script, source, run], env=env, check=True)
        lib = run / "lib"
        assert sorted(p.name for p in lib.glob("Inbox*")) == ["Inbox.md"]
        result = (lib / "Inbox.md").read_text()
        assert result == body.rstrip() + "firstsecond\n", (len(body), len(result), result[-100:])
    except Exception:
        if (run / "log").exists():
            print((run / "log").read_text(errors="replace")[-2500:], file=sys.stderr)
        raise
    print("PASS Quick Note reused the window and appended twice at the end of Inbox.md")
