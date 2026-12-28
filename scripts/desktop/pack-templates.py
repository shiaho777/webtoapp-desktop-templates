import argparse
import gzip
import hashlib
import io
import json
import shutil
import struct
import zipfile
from pathlib import Path

from compiler_pack import build_packs
from release_inventory import write_release
from runtime_pack import KINDS, LIMIT, TARGETS, digest, pack, runtime_metadata


def launcher(source, target):
    data = (source / target).read_bytes()
    windows = source / "windows"
    if target != "WINDOWS_X64" or not windows.exists():
        return data
    files = {"launcher.exe": data}
    for name in ("WebView2Loader.dll", "libunwind.dll", "LICENSE-LLVM.txt"):
        files[name] = (windows / name).read_bytes()
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w", zipfile.ZIP_STORED) as output:
        for name, content in files.items():
            output.writestr(zipfile.ZipInfo(name), content)
    return stream.getvalue()

def runtime(source, dest, target, kind):
    name = f"{target}-{kind}"
    archive = source / (name + ".wtr")
    if not archive.exists():
        return pack(source / target / kind, dest, target, kind)
    pin = json.loads((source / (name + ".json")).read_text(encoding="utf-8"))
    if pin["bytes"] != archive.stat().st_size or not 0 < pin["bytes"] <= LIMIT or digest(archive) != pin["sha256"]:
        raise ValueError(f"Invalid runtime archive {archive}")
    with gzip.open(archive, "rb") as stream:
        magic, size = struct.unpack(">4sI", stream.read(8))
        if magic != b"WTR1" or size > 16 * 1024**2:
            raise ValueError(f"Invalid runtime header {archive}")
        manifest = json.loads(stream.read(size))
        total = sum(entry[1] for entry in manifest["entries"])
        if (manifest["kind"] != kind or manifest["target"] != target or manifest["format"] != 1
                or total != pin["expanded"] or not 0 < total <= LIMIT):
            raise ValueError(f"Incompatible runtime inventory {archive}")
    output = dest / archive.name
    if archive.resolve() != output.resolve():
        shutil.copyfile(archive, output)
    return {**{key: pin[key] for key in ("sha256", "bytes", "expanded")},
            **runtime_metadata(kind, manifest["entries"])}


parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("version")
parser.add_argument("--runtimes", type=Path)
parser.add_argument("--toolchains", type=Path)
parser.add_argument("--sync-android", action="store_true")
args = parser.parse_args()
root = Path(__file__).resolve().parents[2]
assets = root / "app/src/main/assets/desktop"
dest = args.output
dest.mkdir(exist_ok=True, parents=True)
templates = {}
shared = {}
for target in TARGETS:
    data = launcher(args.source, target)
    if b"/Users/" in data or b"/home/runner/work/" in data:
        raise ValueError(f"Unmapped build path in {target}")
    blob = gzip.compress(data, mtime=0)
    (dest / (target + ".gz")).write_bytes(blob)
    embedded = b"webtoapp-engine-pack-v1" in data
    if not embedded:
        raise ValueError(f"Rebuild {target} with embedded engines")
    source = args.runtimes or args.source / "runtimes"
    packs = {kind: runtime(source, dest, target, kind) for kind in KINDS}
    build_packs(args.toolchains or args.source / "toolchains", dest, target, packs, shared)
    templates[target] = {"serverRuntime": embedded, "engines": packs, "bytes": len(data),
                         "compressed": len(blob), "compressedSha256": hashlib.sha256(blob).hexdigest(),
                         "sha256": hashlib.sha256(data).hexdigest()}
write_release(templates, args.version, dest, assets if args.sync_android else None)
print(dest / "templates.json")
