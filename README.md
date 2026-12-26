# WebToApp desktop templates

Generic Tauri runtimes for WebToApp. The release contains three gzip-compressed executable templates and a manifest. The pinned SHA-256 and byte count in `templates.json` apply to the decompressed executable.

| Template | Runtime |
| --- | --- |
| WINDOWS_X64 | Windows x64 with Microsoft WebView2 |
| MACOS_ARM64 | Apple silicon with the system WebKit |
| LINUX_X64 | Linux x86_64 with compatible glibc, GTK 3 and WebKitGTK 4.1 |

The Android builder supplies a project-specific icon, metadata and the website or local assets. These blank executables require a matching runtime directory and cannot run standalone. The macOS executable is unsigned so the builder can sign the completed application bundle.

## Building

With Rust and the [Tauri platform dependencies](https://v2.tauri.app/start/prerequisites/) installed, run `python3 scripts/desktop/build-template.py` on the corresponding platform. The executable is written under `build/desktop/templates/`. Collect the three executables in that folder. Run `python3 scripts/desktop/pack-templates.py build/desktop/templates dist v2.0.0` to create the archives and a new manifest. Rebuilds can have different hashes depending on the toolchain and system libraries.

## Runtime schema 2

The runtime reads UTF-8 JSON from `runtime/config.json` next to the executable on Windows and Linux, or under `Contents/Resources` on macOS. It expects `schema`, `identifier`, `name`, `version`, `javaScript`, `zoom` in basis points, optional `userAgent`, and one of `url` or `entry`. Local entry paths are relative to `runtime/www`. The icon is `runtime/icon.png`.

Third-party Rust components and their license texts are listed in THIRD_PARTY_NOTICES.txt.
