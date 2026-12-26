import hashlib
import os
import platform
import shutil
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[2]
target = root / "build" / "desktop" / "runtime"
templates = root / "build" / "desktop" / "templates"
templates.mkdir(exist_ok=True, parents=True)
system = platform.system()
cpu = platform.machine().lower()
if system == "Darwin" and cpu == "arm64":
    key = "MACOS_ARM64"
elif system == "Windows" and cpu in ("amd64", "x86_64"):
    key = "WINDOWS_X64"
elif system == "Linux" and cpu == "x86_64":
    key = "LINUX_X64"
else:
    raise SystemExit(f"Unsupported template host: {system} {cpu}")
subprocess.run(
    ["cargo", "build", "--manifest-path", "desktop-shell/Cargo.toml", "--locked", "--release"],
    cwd=root,
    env={**os.environ, "CARGO_TARGET_DIR": str(target)},
    check=True,
)
binary = target / "release" / ("wta-desktop.exe" if system == "Windows" else "wta-desktop")
dest = templates / key
shutil.copy2(binary, dest)
if system == "Darwin":
    subprocess.run(["codesign", "--remove-signature", dest], check=True)
    if subprocess.run(["codesign", "-d", dest]).returncode == 0:
        raise SystemExit("The template still has a signature")
print(key, hashlib.sha256(dest.read_bytes()).hexdigest())
