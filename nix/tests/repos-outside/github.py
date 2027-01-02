"""Writes the folder site.py answers from: `octo/garden` with an issue, an
open pull request from a fork, a comment and a check, and two pictures.

    github.py FOLDER WORK   (WORK: the clone the repository was made from)
"""

import json
import pathlib
import subprocess
import sys

folder, work = pathlib.Path(sys.argv[1]), sys.argv[2]
garden = folder / "api.github.com/repos/octo/garden"


def commit(name):
    return subprocess.check_output(["git", "-C", work, "rev-parse", name], text=True).strip()


def says(path, answer):
    file = garden / f"{path}.json" if path else garden.with_name("garden.json")
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(answer))


octo, day = {"login": "octocat"}, "2025-03-0{}T10:00:00Z".format
says("", {"name": "garden", "full_name": "octo/garden", "description": "Beds", "default_branch": "main", "private": False})
says("issues", [
    {"number": 4, "title": "Slugs", "body": "Everywhere.", "user": octo, "labels": [{"name": "pest", "color": "ff0000"}],
     "created_at": day(1), "updated_at": day(1), "closed_at": None},
    {"number": 9, "title": "Water less", "body": "", "user": octo, "labels": [], "pull_request": {},
     "created_at": day(2), "updated_at": day(2), "closed_at": None},
])
says("pulls", [
    {"number": 9, "title": "Water less", "body": "Closes #4", "user": octo, "state": "open", "draft": False, "labels": [],
     "created_at": day(2), "updated_at": day(2), "closed_at": None, "merged_at": None, "merge_commit_sha": None,
     "head": {"ref": "less", "sha": commit("less"), "repo": {"id": 2}},
     "base": {"ref": "main", "sha": commit("main"), "repo": {"id": 1}}},
])
says("issues/comments", [
    {"id": 1, "issue_url": "https://api.github.com/repos/octo/garden/issues/4", "body": "Beer traps.", "user": octo,
     "created_at": day(3), "updated_at": day(3)},
])
says("labels", [])
says("pulls/comments", [])
says("pulls/9/reviews", [])
says(f"commits/{commit('less')}/check-runs", {"total_count": 1, "check_runs": [
    {"name": "CI / test", "status": "completed", "conclusion": "success", "details_url": None, "output": {"title": None},
     "started_at": day(2), "completed_at": day(2)},
]})
says(f"commits/{commit('less')}/status", {"statuses": []})
