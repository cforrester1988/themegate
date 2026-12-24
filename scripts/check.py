"""Runs every check a change has to pass: python3 scripts/check.py"""

import shutil
import subprocess
import sys

CHECKS = [
    # First, because the tests need what these two download.
    [sys.executable, "scripts/reference_themes.py"],
    [sys.executable, "scripts/liquid_engine.py"],
    ["cargo", "fmt", "--check"],
    ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
    ["cargo", "test"],
    ["cargo", "deny", "check"],
    [sys.executable, "scripts/private_words.py"],
]


def main() -> int:
    if shutil.which("cargo") is None:
        print("cargo isn't on the PATH. rustup puts it in ~/.cargo/bin.")
        return 1

    failed: list[str] = []
    for command in CHECKS:
        name = " ".join(command)
        print(f"\n== {name}", flush=True)
        if subprocess.run(command).returncode != 0:
            failed.append(name)

    print()
    for name in failed:
        print(f"FAILED: {name}")
    if not failed:
        print("Every check that ran passed.")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
