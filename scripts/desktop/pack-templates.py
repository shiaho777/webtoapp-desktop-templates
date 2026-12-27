import gzip
import hashlib
import json
import sys
from pathlib import Path

source, output, version = sys.argv[1:]
root = Path(__file__).resolve().parents[2]
assets = root / "app/src/main/assets/desktop"
assets.mkdir(exist_ok=True, parents=True)
dest = Path(output)
dest.mkdir(exist_ok=True, parents=True)
templates = {}
for target in ["MACOS_ARM64", "WINDOWS_X64", "LINUX_X64"]:
    data = (Path(source) / target).read_bytes()
    if b"/Users/" in data or b"/home/runner/work/" in data:
        raise ValueError(f"Unmapped build path in {target}")
    blob = gzip.compress(data, mtime=0)
    (dest / (target + ".gz")).write_bytes(blob)
    templates[target] = {"bytes": len(data), "compressed": len(blob),
                         "compressedSha256": hashlib.sha256(blob).hexdigest(), "sha256": hashlib.sha256(data).hexdigest()}
manifest = json.dumps({"release": version, "schema": 4, "templates": templates}, indent=2) + "\n"
(assets / "templates.json").write_text(manifest)
(dest / "templates.json").write_text(manifest)
print(manifest)
