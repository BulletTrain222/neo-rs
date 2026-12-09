"""A copy of this tree with the level editor taken out, checked to build without it.

The user's rule of 2026-12-08 ("I dont want any of the editor stuff public at all. If I say push
exclude the editor and everything with it.") was why: a push was to send this copy rather than
the folder's history. On 2026-12-09 the user let the editor go public, so pushes take the history
again; the copy and its leak check stay as a check that the game builds without the editor.

What it takes out:
  * the editor's own files (EDITOR_FILES, this script among them);
  * in the shared files, the lines between `editor:begin` and `editor:end` marker lines, and the
    lines ending in an `editor:line` marker (`//` in Rust, `#` in Python and TOML, `<!-- -->` in
    Markdown);
  * a line `//public: CODE` (`#public: CODE`) becomes CODE, at the marker's indentation: what the
    public copy has where the editor changed a line.

Use:
  python scripts/public_tree.py                  the copy of HEAD in private/public_tree, checked
  python scripts/public_tree.py --rev REV        the copy of another commit (WORKTREE: the files as
                                                 they are now, to try markers before a commit)
  python scripts/public_tree.py --compare REV    and the shared files' differences from REV (the
                                                 last public commit, say: they should be the
                                                 changes since then that aren't the editor's)
  python scripts/public_tree.py --build          and `cargo check` of the copy (no warnings allowed)
  python scripts/public_tree.py --sync CLONE     and the copy put over CLONE's files (files the
                                                 copy doesn't have are deleted there); commit and
                                                 push in CLONE afterwards

The leak check fails on any "editor" outside the spec text (ALLOWED) and on the editor's names
anywhere (LEAKS).
"""

import argparse
import difflib
import io
import os
import re
import shutil
import subprocess
import sys
import tarfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The editor's own files: none of them is public.
EDITOR_FILES = {
    "crates/neopets-app/src/level_editor.rs",
    "crates/neopets-app/src/editor_ui.rs",
    "crates/neopets-app/src/level_add.rs",
    "crates/neopets-app/src/added_view.rs",
    "crates/neopets-app/src/quest_view.rs",
    "crates/neopets-app/src/level_tools.rs",
    "crates/neopets-app/src/play/quests.rs",
    "crates/neopets-sim/src/level_edit.rs",
    "docs/LEVEL-EDITOR.md",
    "docs/LEVEL-AI.md",
    "scripts/public_tree.py",
}

# Comment starts by file kind; Markdown's markers are whole HTML comments.
COMMENTS = {".rs": "//", ".py": "#", ".toml": "#", ".cmd": "::"}

# Files whose text may say "editor" (the specs and the original's own debug editors in them).
ALLOWED = re.compile(r"^(specs/|third_party/|docs/SPEC-CHECKLIST\.md$|docs/DEPENDENCIES\.md$|docs/PROVENANCE\.md$)")

# The editor's names: never in the public copy, spec text or not.
LEAKS = re.compile(
    r"level.?edit|editor_ui|editor:|level_add|added_view|quest_view|quests::|user_world|USER_WORLDS|EDITOR_TEST|"
    r"LEVELS_DIR|private/levels|progress_for|keep_progress|\.quests\.txt|New quest:|Quest complete:|edit_warp|edit_go|"
    r"added_here|sync_added|apply_edits|scenery_gen|SceneModel|UserFloor|NEOPETS_NO_EDITS|--no-edits|level_tools|--level-|"
    r"LEVEL-AI|SCRIPT_PAD|script_pad|EDITOR_SCRIPT",
    re.IGNORECASE,
)
WORD = re.compile(r"editor", re.IGNORECASE)


class MarkerError(Exception):
    pass


def strip_text(path, text):
    """The text with the editor's marked lines taken out (see the module's notes)."""
    ext = os.path.splitext(path)[1].lower()
    if ext == ".md":
        begin, end, line_mark, public = "<!-- editor:begin -->", "<!-- editor:end -->", "<!-- editor:line -->", None
    elif ext in COMMENTS:
        c = COMMENTS[ext]
        begin, end, line_mark, public = c + " editor:begin", c + " editor:end", c + " editor:line", c + "public: "
    else:
        return text
    out = []
    depth = 0
    for n, line in enumerate(text.splitlines(keepends=True), 1):
        body = line.rstrip("\r\n")
        s = body.strip()
        if s == begin:
            if depth:
                raise MarkerError(f"{path}:{n}: editor:begin inside another")
            depth = 1
            continue
        if s == end:
            if not depth:
                raise MarkerError(f"{path}:{n}: editor:end with no begin")
            depth = 0
            continue
        if depth:
            continue
        if body.rstrip().endswith(line_mark):
            continue
        if public and s.startswith(public):
            indent = body[: len(body) - len(body.lstrip())]
            out.append(indent + s[len(public):] + line[len(body):])
            continue
        out.append(line)
    if depth:
        raise MarkerError(f"{path}: editor:begin with no end")
    return "".join(out)


def git(*args, cwd=ROOT, binary=False):
    r = subprocess.run(["git", *args], cwd=cwd, capture_output=True)
    if r.returncode:
        sys.exit(f"git {' '.join(args)}: {r.stderr.decode(errors='replace').strip()}")
    return r.stdout if binary else r.stdout.decode("utf-8", errors="replace")


def tree_of(rev):
    """Every file of a commit, path -> bytes, as Git checks them out here; WORKTREE is the files as they are now
    (those Git has, and the new ones it doesn't ignore, but not the hand-off notes, which are never committed)."""
    files = {}
    if rev == "WORKTREE":
        paths = git("ls-files", "-z").split("\0") + git("ls-files", "-z", "--others", "--exclude-standard").split("\0")
        for path in paths:
            full = os.path.join(ROOT, path)
            if path and path != "docs/HANDOFF.md" and os.path.isfile(full):
                with open(full, "rb") as f:
                    files[path] = f.read()
        return files
    with tarfile.open(fileobj=io.BytesIO(git("archive", "--format=tar", rev, binary=True))) as tar:
        for m in tar.getmembers():
            if m.isfile():
                files[m.name] = tar.extractfile(m).read()
    return files


def public_files(rev):
    """The public copy of a commit, path -> bytes, and the marker errors."""
    out, errors = {}, []
    for path, data in tree_of(rev).items():
        if path in EDITOR_FILES:
            continue
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            out[path] = data
            continue
        try:
            out[path] = strip_text(path, text).encode("utf-8")
        except MarkerError as e:
            errors.append(str(e))
    return out, errors


def leaks(files):
    """Lines of the copy that name the editor."""
    found = []
    for path, data in sorted(files.items()):
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError:
            continue
        for n, line in enumerate(text.splitlines(), 1):
            if LEAKS.search(line) or (WORD.search(line) and not ALLOWED.match(path)):
                found.append(f"{path}:{n}: {line.strip()[:140]}")
    return found


def same(a, b):
    return a.replace(b"\r\n", b"\n") == b.replace(b"\r\n", b"\n")


def write_tree(files, out):
    if os.path.isdir(out):
        shutil.rmtree(out)
    for path, data in files.items():
        full = os.path.join(out, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "wb") as f:
            f.write(data)


def compare(files, rev):
    """The copy's differences from another commit (its shared files changed, added or gone)."""
    old = tree_of(rev)
    changed = 0
    for path in sorted(set(files) | set(old)):
        if path not in old:
            print(f"added: {path}")
            changed += 1
        elif path not in files:
            print(f"gone: {path}")
            changed += 1
        elif not same(files[path], old[path]):
            changed += 1
            try:
                a = old[path].decode("utf-8").replace("\r\n", "\n").splitlines()
                b = files[path].decode("utf-8").replace("\r\n", "\n").splitlines()
            except UnicodeDecodeError:
                print(f"changed (binary): {path}")
                continue
            sys.stdout.writelines(line + "\n" for line in difflib.unified_diff(a, b, f"{rev}:{path}", f"public:{path}", n=1, lineterm=""))
    print(f"{changed} files differ from {rev}")


def sync(files, clone):
    """The clone's files made the copy's: changed ones written, missing ones added, others deleted."""
    tracked = set(git("ls-files", "-z", cwd=clone).split("\0")) - {""}
    wrote = removed = 0
    for path in sorted(tracked - set(files)):
        full = os.path.join(clone, path)
        if os.path.isfile(full):
            os.remove(full)
            removed += 1
    for path, data in files.items():
        full = os.path.join(clone, path)
        if os.path.isfile(full):
            with open(full, "rb") as f:
                if same(f.read(), data):
                    continue
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "wb") as f:
            f.write(data)
        wrote += 1
    print(f"{clone}: {wrote} files written, {removed} deleted")
    print(git("status", "--short", cwd=clone) or "(no changes)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--rev", default="HEAD")
    ap.add_argument("--out", default=os.path.join(ROOT, "private", "public_tree"))
    ap.add_argument("--compare", metavar="REV")
    ap.add_argument("--build", action="store_true")
    ap.add_argument("--sync", metavar="CLONE")
    a = ap.parse_args()
    files, errors = public_files(a.rev)
    for e in errors:
        print("marker error:", e)
    found = leaks(files)
    for f in found:
        print("leak:", f)
    if a.compare:
        compare(files, a.compare)
    if errors or found:
        sys.exit(f"{len(errors)} marker errors, {len(found)} lines naming the editor: nothing written")
    write_tree(files, a.out)
    print(f"{len(files)} files in {a.out} (from {a.rev}); no editor left")
    if a.build:
        # A target folder of its own: Cargo names a path crate's build by the crate's place in its workspace, so the
        # copy's crates would take the place of this folder's in a shared one, and a later build here would think the
        # copy's (with no editor) were still current (that happened on 2026-12-08).
        env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(ROOT, "target", "public-copy"))
        cargo = os.path.join(a.out, "scripts", "cargo.cmd")
        r = subprocess.run(["cmd", "/c", cargo, "check", "--workspace", "--all-targets", "--message-format", "short"], cwd=a.out, env=env, capture_output=True)
        text = (r.stdout + r.stderr).decode("utf-8", errors="replace")
        warned = [line for line in text.splitlines() if line.startswith("crates") and ("warning" in line or "error" in line)]
        for line in warned:
            print(line)
        if r.returncode or warned:
            print(text[-3000:])
            sys.exit("the public copy doesn't build cleanly")
        print("the public copy builds with no warnings")
    if a.sync:
        sync(files, a.sync)


if __name__ == "__main__":
    main()
