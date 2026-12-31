"""Verify a stable Quiet release against a reviewed main commit before syncing versions."""
import argparse
import difflib
import hashlib
import re
import subprocess


def git(*args):
    return subprocess.check_output(["git", *args])


PATHS = {
    "Cargo.toml": ["quiet_md"],
    "crates/cli/Cargo.toml": ["quiet_cli"],
    "crates/core/Cargo.toml": ["fdl_core"],
    "Cargo.lock": ["quiet_md", "quiet_cli", "fdl_core"],
    "packaging/windows/quiet-md.iss": [None],
}


def version_of(ref):
    manifest = git("show", f"{ref}:Cargo.toml")
    version = re.search(rb'^name = "quiet_md"\nversion = "(\d+\.\d+\.\d+)"$', manifest, re.M)
    if not version:
        raise ValueError("missing Quiet package version")
    return version[1].decode()


def rewrite(path, data, old, version):
    for name in PATHS[path]:
        prefix = f'name = "{name}"\nversion = ' if name else '  #define AppVersion '
        field = f'{prefix}"{old}"'.encode()
        if data.count(field) != 1:
            raise ValueError(f"{path}: expected one {name or 'installer'} version {old}")
        data = data.replace(field, f'{prefix}"{version}"'.encode(), 1)
    return data


# Only these exact (main, ancestor, release) hunks were reviewed at 2ee19b33.
# Both release fixes were already verified on c0f13946. New edits require review.
REVIEWED_HUNKS = {
    "8753aa690660df4ea9fb6bc6791c5766852429c1": {
        # Mixed LF/CRLF preservation now handles lone CR as well.
        "crates/core/src/markdown.rs": "208a25b0c1353ad19ff08876295a1dac0f68a2f27f77c8bb461aee011848ba05",
        # Source-preserving import moved the old writer; main adds table widths there.
        "crates/core/src/store.rs": "1075b41e64eabdee6852cf007839c9c90cb4f8d23e75fe8f9c103b5199caacbb",
    }
}


def verified_release_hunks(base, release, tree, path):
    # zdiff3 pulls shared edits out of a conflict. A remaining release side
    # identical to the ancestor contributes nothing (e.g. v0.2.19 board saves).
    mode = git("ls-tree", base, path)[:6]
    if mode not in (b"100644", b"100755") or any(git("ls-tree", ref, path)[:6] != mode for ref in (tree, release)):
        return False
    original = git("show", f"{base}:{path}")
    markers = rb"(?m)^(?:<<<<<<<|\|{7}|=======|>>>>>>>)"
    if any(re.search(markers, data) for data in (original, git("show", f"{release}:{path}"))):
        return False
    merged = git("show", f"{tree}:{path}")
    hunk = rb"^<<<<<<< [^\n]*\n(.*?)^\|{7} [^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n"

    def resolve(match):
        main, ancestor, tagged = match.groups()
        if tagged == ancestor:
            return main
        digest = hashlib.sha256(b"\0".join(match.groups())).hexdigest()
        return main if digest == REVIEWED_HUNKS.get(release, {}).get(path) else match[0]

    resolved, count = re.subn(hunk, resolve, merged, flags=re.M | re.S)
    return count > 0 and resolved == original


def verify_release(base, release, version):
    # A release branch can be older than main. Ask Git which changes it would
    # still contribute today, without changing the index or merging the tag.
    trial = subprocess.run(["git", "-c", "merge.conflictStyle=zdiff3", "merge-tree", "--write-tree", "--name-only", "-z", base, release],
                           stdout=subprocess.PIPE, check=False)
    tree, *conflicts = trial.stdout.split(b"\0\0", 1)[0].rstrip(b"\0").decode().split("\0")
    if trial.returncode not in (0, 1) or (trial.returncode and not conflicts):
        raise ValueError("release comparison failed or conflicted; review manually")
    delta = set(git("diff", "--no-renames", "--name-only", "-z", base, tree).decode().split("\0")) - {""}
    for path in conflicts:
        if path in PATHS or path not in delta or not verified_release_hunks(base, release, tree, path):
            raise ValueError(f"{path}: unresolved release conflict; review manually")
        print(f"{path}: kept main; all release conflict hunks verified")
        delta.remove(path)
    old = version_of(base)
    if tuple(map(int, old.split("."))) > tuple(map(int, version.split("."))):
        raise ValueError("release is older than Quiet main")
    if delta - PATHS.keys():
        raise ValueError(f"unintegrated release changes: {sorted(delta - PATHS.keys())[:10]}")
    for path in PATHS:
        rewrite(path, git("show", f"{release}:{path}"), version, version)
        expected = rewrite(path, git("show", f"{base}:{path}"), old, version)
        if git("show", f"{tree}:{path}") != expected or git("ls-tree", base, path)[:6] != git("ls-tree", tree, path)[:6]:
            raise ValueError(f"{path}: unexpected release changes; do not apply")


def update_index(version):
    # Scratch may already carry the previous stable bump while Quiet main
    # still declares an older version. Construct the patch from Scratch's index.
    old = version_of("")
    if tuple(map(int, old.split("."))) > tuple(map(int, version.split("."))):
        raise ValueError("refusing to downgrade Scratch")
    patch = []
    for path in PATHS:
        before = git("show", ":" + path)
        after = rewrite(path, before, old, version)
        patch.extend(difflib.diff_bytes(difflib.unified_diff, before.splitlines(True), after.splitlines(True),
                                       ("a/" + path).encode(), ("b/" + path).encode()))
    if patch:
        subprocess.run(["git", "apply", "--index"], input=b"".join(patch), check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("main", help="reviewed Quiet main SHA")
    parser.add_argument("tag", help="stable tag name, e.g. v0.2.17")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--apply", action="store_true", help="stage verified version changes in a sync worktree")
    mode.add_argument("--verify", metavar="BUILD", help="verify a committed Scratch build against both About values")
    args = parser.parse_args()
    if not re.fullmatch(r"v\d+\.\d+\.\d+", args.tag, re.ASCII):
        parser.error("expected a stable vMAJOR.MINOR.PATCH tag")
    version = args.tag[1:]
    base = git("rev-parse", "--verify", "--end-of-options", args.main + "^{commit}").decode().strip()
    subprocess.run(["git", "merge-base", "--is-ancestor", base, "upstream/main"], check=True)
    tag = "refs/tags/" + args.tag
    refs = dict(line.split()[::-1] for line in git("ls-remote", "--exit-code", "upstream", tag, tag + "^{}").decode().splitlines())
    release = refs.get(tag + "^{}", refs[tag])
    git("fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "upstream", tag)
    verify_release(base, release, version)
    print(f"Quiet {base[:8]} includes {args.tag} apart from any version bump.")
    if args.verify:
        build = git("rev-parse", "--verify", "--end-of-options", args.verify + "^{commit}").decode().strip()
        behind = int(git("rev-list", "--count", f"{build}..{base}"))
        print(f"About: Quiet {version_of(build)} · Scratch {build[:8]} · {behind} behind {base[:8]}")
        if behind:
            parser.error("missing Quiet history; check for squash or rebase")
        if git("show", f"{build}:scripts/scratch/quiet-main.txt").decode().strip() != base:
            parser.error("the recorded Quiet main does not match the reviewed commit")
        for path in PATHS:
            rewrite(path, git("show", f"{build}:{path}"), version, version)
    if args.apply:
        if subprocess.call(["git", "merge-base", "--is-ancestor", base, "HEAD"]):
            if git("rev-parse", "--verify", "MERGE_HEAD").decode().strip() != base:
                parser.error("the reviewed commit must be included in this sync")
        if not git("branch", "--show-current").startswith(b"sync/quiet-"):
            parser.error("apply only on a dedicated sync/quiet- branch")
        update_index(version)


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        raise SystemExit(str(error))
