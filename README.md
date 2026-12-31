# WebToApp desktop templates

WebToApp downloads a launcher for the selected desktop target when you export on Android. It adds a runtime only when the project needs it. Your project stays on the device. No repository, CI account or manual runtime installation is needed for this step.

## Release v9.11.0

The [release assets](https://github.com/shiaho777/webtoapp-desktop-templates/releases/tag/v9.11.0) are for WebToApp builds with the matching schema 9 manifest. The launcher files need project-specific data from the builder and cannot run standalone.

| Target | Default engine | Launcher contents after gzip decompression |
| --- | --- | --- |
| WINDOWS_X64 | WebView2 | ZIP with the PE launcher, WebView2 loader, libunwind and notices |
| MACOS_ARM64 | WKWebView | Mach-O launcher for the Android builder to ad hoc sign after assembly |
| LINUX_X64 | WebKitGTK 4.1 | ELF launcher for compatible x86-64 glibc and GTK 3 systems |

The launcher release uses the existing [v9.2.0 runtime and toolchain assets](https://github.com/shiaho777/webtoapp-desktop-templates/releases/tag/v9.2.0). The manifest pins that release in `runtimeRelease`. Only the three launchers have been rebuilt.

The default engine uses the platform libraries. Selecting Gecko adds a dedicated unbranded Mozilla release-branch runtime. These builds use a separate profile for the exported application. The engine is independent of any installed browser.

| Project or feature | Release asset | Where it is used |
| --- | --- | --- |
| Launcher | `<TARGET>.gz` | Every project |
| Node.js, Python, PHP, Go or Godot | `<TARGET>-<kind>.wtr` | Included with the exported app when needed. WordPress uses PHP. |
| Gecko | `<TARGET>-gecko.wtr` | Included when selected, including with server apps |
| Native extension headers and libraries | `<TARGET>-sdk-<kind>.wtr` | Android builder only, for node, python or php |
| LLVM 19 | `llvm-arm64.wtr` or `llvm-x64.wtr` | Android builder only, selected by phone architecture and shared across targets |

The Android builder pins lengths and SHA-256 digests in its own copy of `templates.json`. It caches complete files only after checking the digest. Engine archives use the WTR1 format inside gzip. Compiler archives use ZIP. The launcher mirror under `dist/` allows fallback to a tagged CDN URL. Large archives are release attachments only.

## Rebuilding

Build the launcher on each target with Rust, Tauri prerequisites and `scripts/desktop/build-template.py`. For an LLVM-MinGW Windows build with dynamic loader dependencies, include WebView2Loader.dll, libunwind.dll and LICENSE-LLVM.txt under the template directory's windows subdirectory. The Windows executable must retain the 256-pixel ICO resource. Use a fresh output folder for each release.

For a launcher-only update, place the three binaries and the Windows companion files in the input directory. Use the v9.2.0 manifest as the runtime base. Run the following command from the repository root.

```sh
python3 scripts/desktop/launcher-update.py build/desktop/templates path/to/runtime-base build/desktop/dist v9.11.0
```

The portable runtime recipes and package version lists live in `scripts/desktop/portable/`. The Gecko downloads use Mozilla release-branch add-on development artifacts. The SDK generator takes matching target headers, import libraries and system libraries. Its manifest binds each SDK to the exact runtime SHA-256. The Android host supplies the executable musl loader. See `scripts/desktop/prepare-sdk.py`, `scripts/desktop/portable-llvm.py` and `scripts/desktop/pack-templates.py` for the input layout and archive formats.

## Sources and licenses

See [third-party notices](THIRD_PARTY_NOTICES.txt), [binary origins](scripts/desktop/portable/sources.json) and [source information](SOURCES.md). Third-party code and binaries retain their respective terms. This project is independent of the upstream projects.
