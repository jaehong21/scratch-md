"""Verify a stable Quiet release against a reviewed main commit before syncing versions."""
import argparse
import re
import subprocess


def git(*args):
    return subprocess.check_output(["git", *args])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("main", help="reviewed Quiet main SHA")
    parser.add_argument("tag", help="stable tag name, e.g. v0.2.17")
    parser.add_argument("--apply", action="store_true", help="stage verified version changes in a sync worktree")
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
    if git("show", f"{release}:Cargo.toml").splitlines().count(f'version = "{version}"'.encode()) != 1:
        parser.error("release manifest does not match the tag")
    if git("rev-parse", base + "^{tree}") == git("rev-parse", release + "^{tree}"):
        print("Identical Quiet trees; no metadata patch needed.")
        return
    old = re.search(rb'^version = "([0-9.]+)"$', git("show", f"{base}:Cargo.toml"), re.M)[1].decode()
    if tuple(map(int, old.split("."))) >= tuple(map(int, version.split("."))):
        parser.error("release is not newer than Quiet main")
    paths = {
        "Cargo.toml": ["quiet_md"],
        "crates/cli/Cargo.toml": ["quiet_cli"],
        "crates/core/Cargo.toml": ["fdl_core"],
        "Cargo.lock": ["quiet_md", "quiet_cli", "fdl_core"],
        "packaging/windows/quiet-md.iss": [None],
    }
    if set(git("diff", "--no-renames", "--name-only", base, release).decode().splitlines()) != paths.keys():
        parser.error("unexpected release delta; review manually and keep the existing version")
    for path, packages in paths.items():
        expected = git("show", f"{base}:{path}")
        for name in packages:
            prefix = f'name = "{name}"\nversion = ' if name else '  #define AppVersion '
            if expected.count(f'{prefix}"{old}"'.encode()) != 1:
                parser.error(f"{path}: unexpected version field")
            expected = expected.replace(f'{prefix}"{old}"'.encode(), f'{prefix}"{version}"'.encode(), 1)
        if git("show", f"{release}:{path}") != expected or git("ls-tree", base, path)[:6] != git("ls-tree", release, path)[:6]:
            parser.error(f"{path}: unexpected release changes; do not apply")
    print(f"Quiet {base[:8]} matches {args.tag} except for package versions.")
    if args.apply:
        if subprocess.call(["git", "merge-base", "--is-ancestor", base, "HEAD"]):
            if git("rev-parse", "--verify", "MERGE_HEAD").decode().strip() != base:
                parser.error("the reviewed commit must be included in this sync")
        if not git("branch", "--show-current").startswith(b"sync/quiet-"):
            parser.error("apply only on a dedicated sync/quiet- branch")
        if f'version = "{version}"'.encode() in git("show", ":Cargo.toml").splitlines():
            print("Scratch already carries this version.")
            return
        patch = git("diff", "--no-ext-diff", "--no-textconv", "--binary", base, release)
        subprocess.run(["git", "apply", "--index"], input=patch, check=True)


if __name__ == "__main__":
    main()
