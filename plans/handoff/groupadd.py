"""Adds grouped commits of a lane on top of the release branch, without touching the working tree.

Usage: groupadd.py NEW_BRANCH GROUPS_FILE   (lines: subject | hash hash ...; empty subject keeps the original)
"""
import subprocess
import sys
from pathlib import Path

REPO = "C:/dev/doclip"


def git(*args: str, data: str | None = None, ok: tuple[int, ...] = (0,)) -> tuple[int, str]:
    raw = subprocess.run(["git", "-C", REPO, *args], input=None if data is None else data.encode(), capture_output=True)
    # Bytes, because text mode would send CRLF to git on Windows.
    r = subprocess.CompletedProcess(raw.args, raw.returncode, raw.stdout.decode(), raw.stderr.decode(errors="replace"))
    if r.returncode not in ok:
        raise SystemExit(f"git {args}: {r.stderr or r.stdout}")
    return r.returncode, r.stdout.strip()


branch, groups = sys.argv[1], Path(sys.argv[2]).read_text(encoding="utf-8")
head = git("rev-parse", "release/v0.17.0")[1]
bad = 0
for line in filter(str.strip, groups.splitlines()):
    subject, _, tokens = line.partition("|")
    subject, shas = subject.strip(), tokens.split()
    parent, tree = head, ""
    # "=web" takes that folder as it is in the last commit: the lane owns it and already has what the
    # release branch changed there.
    owned = [t[1:] for t in shas if t.startswith("=")]
    shas = [t for t in shas if not t.startswith("=")]
    if owned:
        entries = git("ls-tree", parent)[1].splitlines()
        for folder in owned:
            sub = git("rev-parse", f"{shas[-1]}:{folder}")[1]
            entries = [e if e.split("\t")[1] != folder else f"040000 tree {sub}\t{folder}" for e in entries]
        tree = git("mktree", data="\n".join(entries) + "\n")[1]
    else:
        for c in shas:
            code, out = git("merge-tree", "--write-tree", "--name-only", f"--merge-base={c}^", parent, c, ok=(0, 1))
            tree = out.splitlines()[0]
            if code:
                bad += 1
                print("CONFLICT", c, [x for x in out.splitlines() if x.startswith("CONFLICT")])
            parent = git("commit-tree", tree, "-p", head, data="tmp")[1]
    if subject:
        assert len(subject) <= 100, (len(subject), subject)
        lines = []
        for c in shas:
            s, _, b = git("log", "-1", "--format=%s%n%b", c)[1].partition("\n")
            lines.append(f"- {s}" + "".join(f"\n  {x}" for x in b.strip().splitlines()))
        message = subject + "\n\n" + "\n".join(lines)
    else:
        message = git("log", "-1", "--format=%B", shas[0])[1]
    head = git("commit-tree", tree, "-p", head, "-F", "-", data=message + "\n")[1]
if bad:
    sys.exit(1)
git("update-ref", f"refs/heads/{branch}", head)
print("ok", git("rev-list", "--count", f"origin/main..{branch}")[1], "commits")
