"""Prepares the files that gate renders Liquid with: python3 scripts/liquid_engine.py

They land in liquid-engine/, which Git ignores:
- ruby.cwasm: Ruby, compiled for this computer's system and processor.
- library: Shopify's liquid gem and the parts of Ruby's own library that it needs.
- made-by: the versions, sizes and checksums of both. gate reads it before it loads them.

Everything is downloaded at a fixed version and checked. Nothing is done when both files
are as this script would make them.
"""

import hashlib
import io
import json
import platform
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path

FOLDER = Path(__file__).resolve().parent.parent / "liquid-engine"
FILES = ["library", "ruby.cwasm"]

# gate only loads files with the versions that src/core/engine/made_by.rs names.
RUBY_VERSION = "3.3.3"
LIQUID_VERSION = "5.14.1"

# Ruby (BSD-2-Clause), built by the Ruby project for WebAssembly. Newer builds
# lack bigdecimal, which the gem needs.
RUBY = (
    "https://github.com/ruby/ruby.wasm/releases/download/2.10.1/ruby-3.3-wasm32-unknown-wasip1-full.tar.gz",
    "dbac3c095a87bacca4fd421c97f17723a956ad724dd4472d0e9fdf02d2a5fdd1",
)
# Shopify's own Liquid (MIT).
LIQUID = (
    f"https://rubygems.org/downloads/liquid-{LIQUID_VERSION}.gem",
    "b75119f149a67a667593587119cd6ec19926a198ef714bd49d859768d505d42c",
)
# Compiles Ruby (Apache-2.0 with LLVM exception). The version has to be the one in
# Cargo.toml, because gate only loads files from the same version.
WASMTIME_VERSION = "52.0.1"
WASMTIME_CHECKSUMS = {
    "x86_64-linux": "d9ba28a44c5eef07c6ca9290264433087895a601aef48ba7ea37d92922fdca9b",
    "aarch64-linux": "58149ae79333e859908004dfeeac34648bf47b69a82e255a7971693365f829ca",
    "x86_64-macos": "cbd8df41601b1a0dd9cd38909b53e70fb00b4fcacbd93bb1308d4f00643dac1f",
    "aarch64-macos": "3b4db97627b6f58737f9fda994a861a49a38044382eaf357625233361fa57ef3",
}
# gate is built without these features, so the compiled file mustn't expect them.
# With fuel, gate can stop a render after a number of steps.
WASMTIME_OPTIONS = (
    "gc-support=n,concurrency-support=n,threads=n,exceptions=n,"
    "component-model=n,component-model-map=n,fuel=1"
)

RUBY_ROOT = "ruby-3.3-wasm32-unknown-wasip1-full/usr/local"
# What the gem requires from Ruby's library, as files or whole folders.
RUBY_LIBRARY = [
    "English.rb", "base64.rb", "bigdecimal.rb", "cgi.rb", "cgi/", "date.rb", "json.rb", "json/",
    "ostruct.rb", "psych.rb", "psych/", "set.rb", "time.rb", "yaml.rb",
]  # fmt: skip


def download(url: str, expected: str) -> bytes:
    print(f"Downloading {url}", flush=True)
    try:
        with urllib.request.urlopen(url, timeout=60) as response:
            content: bytes = response.read()
    except OSError as error:  # No connection, no such page, or it took too long.
        sys.exit(f"{url} can't be downloaded: {error}. Run this script again with a connection.")
    found = hashlib.sha256(content).hexdigest()
    if found != expected:
        sys.exit(f"{url} has the checksum {found}, not {expected}.")
    return content


def files_in(archive: bytes) -> dict[str, bytes]:
    """The files of a tar archive by name. They stay in memory, so no name can lead elsewhere."""
    files: dict[str, bytes] = {}
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        for member in tar:
            content = tar.extractfile(member)
            if content is not None:
                files[member.name.removeprefix("./")] = content.read()
    return files


def system_name() -> str:
    """This computer in the words of wasmtime's downloads."""
    processor = {"arm64": "aarch64"}.get(platform.machine(), platform.machine())
    system = {"Darwin": "macos"}.get(platform.system(), platform.system().lower())
    name = f"{processor}-{system}"
    if name not in WASMTIME_CHECKSUMS:
        sys.exit(f"The Liquid engine can't be prepared on {name} yet.")
    return name


def compile_ruby(module: bytes, target: Path) -> None:
    name = f"wasmtime-v{WASMTIME_VERSION}-{system_name()}"
    url = f"https://github.com/bytecodealliance/wasmtime/releases/download/v{WASMTIME_VERSION}/{name}.tar.xz"
    wasmtime = files_in(download(url, WASMTIME_CHECKSUMS[system_name()]))[f"{name}/wasmtime"]
    print("Compiling Ruby, which takes about 10 seconds", flush=True)
    program = target.with_name("wasmtime")
    program.write_bytes(wasmtime)
    program.chmod(0o755)
    source = target.with_name("ruby.wasm")
    source.write_bytes(module)
    command = [str(program), "compile", "-W", WASMTIME_OPTIONS, str(source), "-o", str(target)]
    if subprocess.run(command).returncode != 0:
        sys.exit("wasmtime couldn't compile Ruby. Its message is above.")


def write_library(ruby: dict[str, bytes], target: Path) -> None:
    """Writes all library files into one, each after a line with its name and size.

    src/core/engine/ruby/loader.rb reads it.
    """
    library: dict[str, bytes] = {}
    root = f"{RUBY_ROOT}/lib/ruby/3.3.0/"
    for name, content in ruby.items():
        short = name.removeprefix(root)
        in_folder = short.startswith(tuple(entry for entry in RUBY_LIBRARY if entry.endswith("/")))
        if name.startswith(root) and (short in RUBY_LIBRARY or in_folder):
            library[short] = content
    gem = files_in(files_in(download(*LIQUID))["data.tar.gz"])
    for name, content in gem.items():
        if name.startswith("lib/"):
            library[name.removeprefix("lib/")] = content

    with target.open("wb") as file:
        file.write(f"{len(library)}\n".encode())
        for name, content in sorted(library.items()):
            file.write(f"{name} {len(content)}\n".encode() + content)


def checksum(file: Path) -> str:
    return hashlib.sha256(file.read_bytes()).hexdigest()


def is_finished() -> bool:
    """Whether this script, as it is now, made both files, and nothing has changed them."""
    try:
        made_by = json.loads((FOLDER / "made-by").read_text())
        return made_by["script"] == checksum(Path(__file__)) and all(
            checksum(FOLDER / name) == made_by["files"][name]["sha256"] for name in FILES
        )
    except (OSError, ValueError, KeyError, TypeError):
        return False


def main() -> int:
    if is_finished():
        print(f"The Liquid engine is in {FOLDER}")
        return 0

    FOLDER.mkdir(exist_ok=True)
    # Everything is made in a folder beside the old files and moved at the end, because
    # a gate that is running reads from them. made-by comes last: until then, gate sees
    # that the new files don't fit the old one.
    with tempfile.TemporaryDirectory(dir=FOLDER) as folder:
        new = Path(folder)
        ruby = files_in(download(*RUBY))
        write_library(ruby, new / "library")
        compile_ruby(ruby[f"{RUBY_ROOT}/bin/ruby"], new / "ruby.cwasm")
        made_by = {
            "script": checksum(Path(__file__)),
            "ruby": RUBY_VERSION,
            "liquid": LIQUID_VERSION,
            "wasmtime": WASMTIME_VERSION,
            "system": system_name(),
            "files": {
                name: {"size": (new / name).stat().st_size, "sha256": checksum(new / name)}
                for name in FILES
            },
        }
        (new / "made-by").write_text(json.dumps(made_by, indent=2) + "\n")
        for name in [*FILES, "made-by"]:
            (new / name).replace(FOLDER / name)
    print(f"The Liquid engine is in {FOLDER}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
