#!/usr/bin/env python3
"""Replay recorded games, each under the rules it was played with.

    python3 scripts/replay.py FOLDER [--orders] [--now]

A game remembers a fingerprint of its rules. For older ones this finds the commit, builds that
version in target/old-rules/ and lets it replay its own games. --now plays every game under
today's rules instead: what those players' orders would have led to after a change.
Each version writes what happened, shift by shift, to FOLDER/played/<rules>.json."""
import json, os, pathlib, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = "crates/isoshards-sim/src"
ENV = {**os.environ, "PATH": f"{pathlib.Path.home()}/.cargo/bin:{os.environ['PATH']}"}


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], check=True, capture_output=True).stdout


def fingerprint(files):
    """The same sum as crates/isoshards-sim/build.rs"""
    h = 0xCBF29CE484222325
    for b in b"".join(files):
        h = (h ^ b) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def rules_at(commit):
    names = sorted(n for n in git("ls-tree", "-r", "--name-only", commit, SRC).decode().split() if n.endswith(".rs"))
    return fingerprint([git("show", f"{commit}:{n}") for n in names])


def build(folder):
    subprocess.run(["cargo", "build", "--release", "--quiet", "-p", "isoshards-eval"], cwd=folder, env=ENV, check=True)
    return pathlib.Path(folder) / "target/release/isoshards-eval"


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if len(args) != 1:
        sys.exit(__doc__)
    folder = pathlib.Path(args[0]).resolve()
    games = {}
    for f in sorted(folder.glob("*.json")):
        games.setdefault(json.loads(f.read_text())["rules"], []).append(f)
    if not games:
        sys.exit(f"No games in {folder}")
    now = fingerprint([f.read_bytes() for f in sorted((ROOT / SRC).glob("*.rs"))])
    if "--now" in sys.argv:
        games = {now: [f for group in games.values() for f in group]}
    commits = None
    out = folder / "played"
    out.mkdir(exist_ok=True)
    fine = True
    for rules, files in games.items():
        print(f"\nRules {rules}{' (today)' if rules == now else ''}", flush=True)
        if rules == now:
            program = build(ROOT)
        else:
            if commits is None:
                commits = {rules_at(c): c for c in git("log", "--all", "--format=%H", "--", SRC).decode().split()}
            if rules not in commits:
                print(f"  No commit has these rules, so {len(files)} games cannot be replayed.")
                fine = False
                continue
            old = ROOT / "target/old-rules" / rules
            if not old.exists():
                old.mkdir(parents=True)
                tar = subprocess.Popen(["git", "-C", str(ROOT), "archive", commits[rules]], stdout=subprocess.PIPE)
                subprocess.run(["tar", "-x", "-C", str(old)], stdin=tar.stdout, check=True)
            program = build(old)
        with tempfile.TemporaryDirectory() as group:
            for f in files:
                shutil.copy(f, group)
            extra = ["--orders"] if "--orders" in sys.argv else []
            name = "now" if "--now" in sys.argv else rules
            fine &= subprocess.run([program, "--replay", group, "--json", out / f"{name}.json", *extra]).returncode == 0
    sys.exit(not fine)


if __name__ == "__main__":
    main()
