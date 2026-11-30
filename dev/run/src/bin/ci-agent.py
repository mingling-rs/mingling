"""Lock free CI orchestration for the mingling project.

Runs the same `cargo ci` steps as `ci.py` without the `git-lock` / `git-unlock`
pair, so an agent can check the tree without making temporary commits in it.
The checks run first, then the refresh tools. Because there is no unlock to
compare against, the script takes a read only `git status --porcelain` snapshot
before the refresh and reports the paths the refresh changed, failing when that
set is not empty: stale generated files are the one thing the lock pair used to
catch.

The script locates the git repository root and runs with it as the working
directory, so it can be invoked from anywhere inside the repo.

Usage: ./run.sh ci-agent
"""

import os
import subprocess
import sys
from pathlib import Path

# The checking steps, in execution order, as (command, args) pairs.
CHECKS: list[tuple[str, list[str]]] = [
    ("report-clean", []),
    ("build-check", []),
    ("clippy-check", []),
    ("test-all", []),
    ("example-check", []),
    ("markdown-check-all", []),
    ("markdown-compare-all", []),
    ("docs-check", []),
]

# The steps that write generated files. They run after every check passed.
REFRESH: list[tuple[str, list[str]]] = [
    ("example-refresh", []),
    ("docsify-refresh", []),
    ("features-refresh", []),
]


def find_repo_root() -> Path:
    """Return the nearest ancestor directory containing `.git`."""
    current = Path.cwd()
    for directory in (current, *current.parents):
        if (directory / ".git").is_dir():
            return directory
    raise SystemExit("error: not inside a git repository")


def status_snapshot(root: Path) -> set[str] | None:
    """The porcelain lines of the working tree, or nothing when git cannot say.

    Read only: it records what is already changed so the refresh can be told
    apart from the caller's own edits. A tree with a change of its own before
    the run keeps that line in both snapshots, so only paths the refresh
    touched show up as new.
    """
    result = subprocess.run(
        ["git", "--no-optional-locks", "status", "--porcelain"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return None
    return set(result.stdout.splitlines())


def run_step(command: str, args: list[str]) -> int:
    """Run one `cargo ci` step and return its exit code."""
    print(f"==> cargo ci {' '.join([command, *args])}")
    result = subprocess.run(["cargo", "ci", command, *args], check=False)
    return result.returncode


def main() -> int:
    root = find_repo_root()
    os.chdir(root)

    try:
        print(
            (root / "docs" / "res" / "ci_banner.txt").read_text(encoding="utf-8"),
            end="",
        )
    except OSError:
        pass

    for command, args in CHECKS:
        code = run_step(command, args)
        if code != 0:
            print(
                f"error: step `{command}` failed with exit code {code}", file=sys.stderr
            )
            return code

    before = status_snapshot(root)

    for command, args in REFRESH:
        code = run_step(command, args)
        if code != 0:
            print(
                f"error: step `{command}` failed with exit code {code}", file=sys.stderr
            )
            return code

    after = status_snapshot(root)
    if before is not None and after is not None:
        changed = sorted(after - before)
        if changed:
            print(
                "error: the refresh steps wrote files that were clean before the run; "
                "review them and include them in the change:",
                file=sys.stderr,
            )
            for line in changed:
                print(f"  {line}", file=sys.stderr)
            return 1

    print("ci-agent: all steps passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
