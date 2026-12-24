"""Downloads what the tests and scripts/parity.py use: themes, the object list and Liquid's tests.

They land in reference-themes/, which Git ignores, because Shopify's licences
don't allow copies of the themes here. What's already there isn't downloaded again.
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path

FOLDER = Path(__file__).resolve().parent.parent / "reference-themes"

# Shopify's repositories on GitHub, each at the commit the recorded findings belong to.
COMMITS = {
    "horizon": "4a79bff25ea2fa653193e9486a8f3c51a39be968",
    "dawn": "ff017e5e8e628baecea4dd43fc94b6c1116fee3e",
    "theme-liquid-docs": "f1584881136654abb06c5dd6de7364f98c815431",
    # Version 2.1.0 of the tests that Shopify publishes for Liquid engines (MIT).
    "liquid-spec": "dac7f182025c27da1f76723596973e996942ff85",
}


def git(folder: Path, *arguments: str) -> str:
    # The folder's own .git is named, so a broken download can't fall back to this repository.
    command = ["git", f"--git-dir={folder / '.git'}", f"--work-tree={folder}", *arguments]
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, text=True).stdout.strip()


def download(name: str, commit: str) -> None:
    # Moved into place at the end, so an interrupted download isn't taken for a finished one.
    partial = FOLDER / f"{name}.partial"
    if partial.exists():
        shutil.rmtree(partial)
    partial.mkdir(parents=True)
    git(partial, "init", "--quiet")
    git(partial, "fetch", "--quiet", "--depth=1", f"https://github.com/Shopify/{name}", commit)
    git(partial, "checkout", "--quiet", "--detach", commit)
    partial.rename(FOLDER / name)


def problem_with(name: str, commit: str) -> str | None:
    """Why the downloaded folder can't be used, or None when it's as it should be."""
    folder = FOLDER / name
    if git(folder, "rev-parse", "HEAD") != commit:
        return f"{folder} is at another commit than {commit[:7]}"
    if git(folder, "status", "--porcelain"):
        return f"{folder} has changed files"
    return None


def main() -> int:
    # A prompt for a password would hang a run nobody is watching.
    os.environ["GIT_TERMINAL_PROMPT"] = "0"
    failed = False
    for name, commit in COMMITS.items():
        try:
            if not (FOLDER / name).exists():
                print(f"Downloading {name} at {commit[:7]}", flush=True)
                download(name, commit)
            problem = problem_with(name, commit)
        except subprocess.CalledProcessError as error:
            problem = f"Git failed for {name}: {error}"
        if problem:
            print(f"{problem}. Remove that folder and run this script again.")
            failed = True
    if not failed:
        print(f"The reference themes are in {FOLDER}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
