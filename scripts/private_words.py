"""Searches the files and the whole Git history for the words that must stay private.

The words come from .agents/local.md, which Git ignores. Without that file, as
in CI, the search is skipped. The words themselves are never printed.
"""

import os
import subprocess
import sys
from pathlib import Path

HEADING = "## Words that must not appear"
COMMIT_MARK = b"\x00commit "


def git(*arguments: str) -> bytes:
    return subprocess.run(["git", *arguments], check=True, stdout=subprocess.PIPE).stdout


def word_list() -> Path:
    """The file in the main checkout, because other worktrees don't have a copy."""
    git_folder = git("rev-parse", "--path-format=absolute", "--git-common-dir")
    return Path(os.fsdecode(git_folder.strip())).parent / ".agents/local.md"


def read_words(path: Path) -> list[bytes]:
    """The comma-separated words under the heading."""
    words: list[bytes] = []
    in_list = False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            in_list = line.startswith(HEADING)
        elif in_list:
            words += [word.strip().lower().encode() for word in line.split(",") if word.strip()]
    return words


def places() -> dict[str, bytes]:
    """Everything to search, by the name to show when a word is found there."""
    found: dict[str, bytes] = {}

    # New files that aren't committed yet count too, so a word is caught before it gets in.
    names = git("ls-files", "-z", "--cached", "--others", "--exclude-standard")
    found["file names"] = names
    for name in filter(None, names.split(b"\0")):
        path = Path(os.fsdecode(name))
        if path.is_symlink():
            found[f"link {path}"] = os.fsencode(os.readlink(path))
        elif path.is_file():
            found[f"file {path}"] = path.read_bytes()

    found["branch and tag names"] = git("for-each-ref", "--format=%(refname)")
    found["tag messages"] = git("for-each-ref", "--format=%(contents)", "refs/tags")

    # -m shows what a merge itself changed, and --text shows binary files.
    history = git(
        "log", "--all", "-p", "-m", "--text", "--no-renames", "--no-color",
        "--no-ext-diff", "--no-textconv",
        "--format=%x00commit %H%n%an %ae%n%cn %ce%n%B",
    )  # fmt: skip
    for commit in history.split(COMMIT_MARK)[1:]:
        commit_id = commit[:12].decode()
        found[f"commit {commit_id}"] = found.get(f"commit {commit_id}", b"") + commit
    return found


def main() -> int:
    os.chdir(os.fsdecode(git("rev-parse", "--show-toplevel").strip()))
    path = word_list()
    if not path.is_file():
        print("Private words: skipped, there is no .agents/local.md here.")
        return 0

    words = read_words(path)
    if not words:
        print(f'Private words: no words found under "{HEADING}" in {path}.')
        return 1

    hits = [name for name, text in places().items() if any(word in text.lower() for word in words)]
    for name in hits:
        print(f"Private word in {name}")
    if hits:
        return 1
    print("Private words: none found in the files or the history.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
