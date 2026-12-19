#!/usr/bin/env python3
"""One-shot Phase 0 deploy for the agent fleet.

Creates (if missing) and pushes the local scaffold to GitHub:
  - webdevshayan/skills    (public)
  - webdevshayan/agents-db (private)

SECURITY CONTRACT
  - GH_TOKEN must be in the environment. It is used ONLY in the Authorization
    header of api.github.com requests. It is never printed, never logged, and
    never written to any file.
  - First push commits directly to main (Phase 0 bootstrap of an empty repo —
    nothing to review yet). Every later change goes through a PR, per fleet
    policy.

Usage
  export GH_TOKEN=<fresh token with repo scope>   # the LEAKED one must be revoked
  python3 deploy.py --root /path/to/fleet-bootstrap --owner webdevshayan
"""
import argparse
import base64
import json
import pathlib
import sys
import urllib.error
import urllib.request


def api(method, path, token, body=None, allow_404=False):
    req = urllib.request.Request("https://api.github.com" + path, method=method)
    req.add_header("Authorization", "Bearer " + token)
    req.add_header("Accept", "application/vnd.github+json")
    req.add_header("X-GitHub-Api-Version", "2022-11-28")
    data = None
    if body is not None:
        data = json.dumps(body).encode()
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, data=data, timeout=60) as r:
            raw = r.read()
            return json.loads(raw) if raw else {}
    except urllib.error.HTTPError as e:
        if allow_404 and e.code == 404:
            e.read()
            return None
        detail = e.read().decode(errors="replace")[:400]
        raise SystemExit(f"GitHub API {method} {path} -> HTTP {e.code}: {detail}")


def ensure_repo(owner, name, description, private, token):
    r = api("GET", f"/repos/{owner}/{name}", token, allow_404=True)
    if isinstance(r, dict) and r.get("full_name"):
        print(f"repo exists: {owner}/{name}")
        return
    try:
        api("POST", "/user/repos", token, {
            "name": name,
            "description": description,
            "private": private,
            "auto_init": True,
        })
        print(f"repo created: {owner}/{name} ({'private' if private else 'public'})")
    except SystemExit:
        # 422 already exists on some accounts -> re-check then continue
        r = api("GET", f"/repos/{owner}/{name}", token)
        if isinstance(r, dict) and r.get("full_name"):
            print(f"repo exists: {owner}/{name}")
        else:
            raise


def push_tree(owner, name, root: pathlib.Path, token, message):
    ref = api("GET", f"/repos/{owner}/{name}/git/ref/heads/main", token)
    base_commit = ref["object"]["sha"]
    commit = api("GET", f"/repos/{owner}/{name}/git/commits/{base_commit}", token)
    base_tree = commit["tree"]["sha"]

    entries = []
    files = [p for p in sorted(root.rglob("*"))
             if p.is_file() and ".git" not in p.parts and p.name != ".DS_Store"]
    for p in files:
        rel = p.relative_to(root).as_posix()
        blob = api("POST", f"/repos/{owner}/{name}/git/blobs", token, {
            "content": base64.b64encode(p.read_bytes()).decode(),
            "encoding": "base64",
        })
        entries.append({"path": rel, "mode": "100644", "type": "blob", "sha": blob["sha"]})

    tree = api("POST", f"/repos/{owner}/{name}/git/trees", token, {
        "base_tree": base_tree, "tree": entries})
    new_commit = api("POST", f"/repos/{owner}/{name}/git/commits", token, {
        "message": message, "tree": tree["sha"], "parents": [base_commit]})
    api("PATCH", f"/repos/{owner}/{name}/git/refs/heads/main", token, {
        "sha": new_commit["sha"]})
    return len(entries)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent),
                    help="fleet-bootstrap directory (contains skills/ and agents-db/)")
    ap.add_argument("--owner", default="webdevshayan")
    args = ap.parse_args()

    token = os.environ.get("GH_TOKEN")
    if not token:
        raise SystemExit("ERROR: export GH_TOKEN first (never hardcode it). "
                         "And revoke the old leaked token before deploying a new one.")
    root = pathlib.Path(args.root).resolve()
    if not (root / "skills").is_dir() or not (root / "agents-db").is_dir():
        raise SystemExit(f"expected skills/ and agents-db/ under {root}")

    ensure_repo(args.owner, "skills",
                "Internal skill library for Shayan AI agent fleet", False, token)
    ensure_repo(args.owner, "agents-db",
                "Shared brain, memory, leaderboard, coaching for the fleet", True, token)

    n = push_tree(args.owner, "skills", root / "skills", token,
                  "Phase 0 bootstrap: skill registry (SKILL.md per skill)")
    print(f"skills: pushed {n} files")
    m = push_tree(args.owner, "agents-db", root / "agents-db", token,
                  "Phase 0 bootstrap: state, memory, metrics, targets, scripts, feed")
    print(f"agents-db: pushed {m} files")
    print("DEPLOY DONE — verify at github.com/%s/skills and github.com/%s/agents-db"
          % (args.owner, args.owner))


if __name__ == "__main__":
    import os
    main()
