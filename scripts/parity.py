"""Compares gate with Shopify's CLI on one theme: python3 scripts/parity.py <theme folder>

The checks that only gate has are left out.

Both get the same object list, from reference-themes/, and a home folder made
for the run, so neither can change the list they normally share. It needs the
`shopify` command and only reads the theme.
"""

import json
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path
from typing import NamedTuple
from urllib.parse import unquote

REPOSITORY = Path(__file__).resolve().parent.parent
OBJECT_LIST = REPOSITORY / "reference-themes/theme-liquid-docs"
TARGET = REPOSITORY / "target"
# The first line of a finding, as src/core/report/text.rs writes it. Lines of
# code can't match, because they start with a space or a line number.
FINDING = re.compile(r"([^\s\d].*?):(\d+):(\d+): (error|warning|info)\[(\w+)\]: (.*)")
# Checks that Shopify's CLI doesn't have. The list in src/check/runner.rs has the same ones.
OWN_CHECKS = {
    "MetafieldValue",
    "UndefinedMetafield",
    "UndefinedMetaobject",
    "UndefinedSetting",
    "UnknownObjectProperty",
    "UnknownProperty",
}


class Finding(NamedTuple):
    path: str
    line: int
    column: int
    severity: str
    check: str
    message: str


def run(command: list[str], home: str) -> str:
    environment = os.environ | {
        "HOME": home,
        "XDG_CACHE_HOME": f"{home}/.cache",
        "SHOPIFY_TLD_ROOT": str(OBJECT_LIST),
        "SHOPIFY_CLI_NO_ANALYTICS": "1",
        # Without this, Shopify's CLI can replace its own global install with a
        # newer version, because the new home folder doesn't hold the user's choice.
        "CI": "1",
    }
    result = subprocess.run(
        command, env=environment, capture_output=True, text=True, encoding="utf-8"
    )
    # Both end with 0 or 1 when they finished.
    if result.returncode not in (0, 1):
        sys.exit(f"{command[0]} ended with code {result.returncode}:\n{result.stderr}")
    return result.stdout


def theme_root(theme: Path, home: str) -> Path:
    """The folder that `root` in the config points to, or the theme's own folder."""
    config = run(["shopify", "theme", "check", "--path", str(theme), "--print"], home)
    # Indented when the theme has a shopify.theme.toml, under its environment's name.
    match = re.search(r"^ *rootUri: file://(.+)$", config, re.MULTILINE)
    if match is None:
        sys.exit("Shopify's CLI didn't say where the theme's files are.")
    return Path(unquote(match.group(1)))


def shopify_findings(theme: Path, home: str) -> list[Finding]:
    # gate's paths start at the theme's root, and the CLI's are absolute.
    root = theme_root(theme, home)
    output = run(["shopify", "theme", "check", "--path", str(theme), "--output", "json"], home)
    return [
        Finding(
            Path(issue["filePath"]).relative_to(root).as_posix(),
            issue["startRow"],
            issue["startColumn"],
            issue["severity"],
            issue["check"],
            # gate's message can go on over several lines, and only the first is compared.
            issue["message"].split("\n")[0].rstrip(),
        )
        for issue in json.loads(output)["issues"]
    ]


def gate_findings(theme: Path, home: str) -> list[Finding]:
    output = run([str(TARGET / "release/gate"), "check", str(theme)], home)
    findings: list[Finding] = []
    for line in output.split("\n"):
        if match := FINDING.fullmatch(line):
            path, row, column, severity, check, message = match.groups()
            if check in OWN_CHECKS:
                continue
            findings.append(
                Finding(path, int(row), int(column), severity, check, message.rstrip())
            )
    return findings


def main() -> int:
    if len(sys.argv) != 2 or not Path(sys.argv[1]).is_dir():
        print(__doc__)
        return 2
    if not OBJECT_LIST.is_dir():
        print("Run python3 scripts/reference_themes.py first.")
        return 2
    theme = Path(sys.argv[1]).resolve()
    # Named here, because CARGO_TARGET_DIR could send the new build somewhere else.
    build = ["cargo", "build", "--release", "--quiet", "--target-dir", str(TARGET)]
    subprocess.run(build, cwd=REPOSITORY, check=True)

    with tempfile.TemporaryDirectory() as home:
        # Counted, because the same finding can be reported twice.
        theirs = Counter(shopify_findings(theme, home))
        ours = Counter(gate_findings(theme, home))

    differences = [("only Shopify", finding) for finding in (theirs - ours).elements()]
    differences += [("only gate", finding) for finding in (ours - theirs).elements()]
    for side, finding in sorted(differences, key=lambda difference: difference[1]):
        path, row, column, severity, check, message = finding
        print(f"{side}: {path}:{row}:{column}: {severity}[{check}]: {message}")

    if differences:
        print(f"{len(differences)} differences")
        return 1
    print(f"No differences in {theirs.total()} findings")
    return 0


if __name__ == "__main__":
    sys.exit(main())
