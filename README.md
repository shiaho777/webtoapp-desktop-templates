# WebToApp desktop templates

Generic Tauri runtimes for WebToApp. The release contains three gzip-compressed executable templates and a manifest. In `templates.json`, `compressedSha256` and `compressed` identify the downloaded gzip file. `sha256` and `bytes` identify the uncompressed executable. The tagged `dist/` directory mirrors the same three archives for CDN access. Always check both hashes and sizes against a trusted manifest.

| Template | Runtime |
| --- | --- |
| WINDOWS_X64 | Windows x64 with Microsoft WebView2 |
| MACOS_ARM64 | Apple silicon with the system WebKit |
| LINUX_X64 | Linux x86_64 with compatible glibc, GTK 3 and WebKitGTK 4.1 |

The Android builder supplies a project-specific icon, metadata and the website or local assets. These blank executables require a matching runtime directory and cannot run standalone. The macOS executable is unsigned so the builder can sign the completed application bundle.

Schema 7 adds Gecko via a dedicated desktop Firefox application window and profile. The Android builder provides the matching chrome resources. Set WTA_FIREFOX_BIN to an absolute path for nonstandard Firefox installations. The default engine on each platform is listed above.

The runtime supports explicit popup and download policies, private sessions, and click-to-pause refresh countdowns. Downloads are saved under the system Downloads folder or the app data directory for private downloads. Click the timer a second time to resume with the remaining time.

## Building

With Rust and the [Tauri platform dependencies](https://v2.tauri.app/start/prerequisites/) installed, run `python3 scripts/desktop/build-template.py` on the corresponding platform. The executable is written under `build/desktop/templates/`. Collect the three executables in that folder. Run `python3 scripts/desktop/pack-templates.py build/desktop/templates dist v9.1.0` to create the archives and a new manifest. Rebuilds can have different hashes depending on the toolchain and system libraries.

## Runtime schema 9

For unprotected apps, the runtime reads UTF-8 JSON from `runtime/config.json` next to the executable on Windows and Linux, or under `Contents/Resources` on macOS. It expects `schema`, `identifier`, `name`, `version`, `javaScript`, `zoom` in basis points, optional `userAgent`, and one of `url` or `entry`. Local entry paths are relative to `runtime/www`. The icon is `runtime/icon.png`. Schema 7 also requires `floatingBack`, `overscroll`, `persistCookies`, `freshSession`, `resumeLastPage`, `downloads`, `blockPopups`, `showCountdown` and `scripts` (a list of `code` and `runAt` objects). Optional `background` is an RGB byte array. Optional `refreshSeconds` accepts integers from 5 through 600.

A floating back button appears when page navigation can go back. Setting overscroll to false disables the root overscroll effect using CSS. These controls require JavaScript and apply to the main frame on the entry origin.

Private sessions are used when freshSession is true or persistCookies is false. Reading position can be restored on the original web origin for URLs without a query or fragment. Set resumeLastPage only for persistent web sessions with scripting enabled.

Scripts and timed reloads require JavaScript. They run in the main frame on the configured origin. Enabled user scripts run at DOCUMENT_START, DOCUMENT_END or DOCUMENT_IDLE. The runtime does not provide Android native bridges. Only bundle scripts and websites you trust.

Third-party Rust components and their license texts are listed in THIRD_PARTY_NOTICES.txt.

Schema 9 supports offline activation and protected projects. The local prompt opens before the site. Application icons, file names, public gate labels and the generic runtime remain visible. Use a unique password. A saved local activation can grant access to others using the same OS account. Local use counters are not a licensing server.

Schema 9 supports authenticated HTTP and SOCKS5, PAC routing, host filtering and signed online activation. Proxy secrets and remote verification settings require a password-protected project. HTTPS verification requires a P-256 signature and a fresh nonce on every launch. The PAC evaluator runs in a separate QuickJS context with bounded memory and execution time. Supported directives are DIRECT, PROXY, HTTP and SOCKS5. Hosts with restricted network access should use trusted PAC sources only.

On niri, add the contents of the exported webtoapp-protected.kdl to the active compositor configuration. Protected GTK windows use the app ID io.webtoapp.protected. The rule applies to automatic screenshots and screencasts. The interactive screenshot UI can still capture a user-selected area. X11 clients cannot exclude their window from an arbitrary screen reader.


Version 9.1.0 uses matching Android builder assets and the schema 9 envelope. PAC scripts can use dnsResolve, isResolvable, isInNet with hostnames, dnsResolveEx and isResolvableEx. Lookups run through the system resolver within a per-decision time and query budget. The profile launcher hands Gecko a short-lived configuration outside the persistent profile. On Wayland, the unlock window and protected Firefox window share the same app ID as protected GTK webviews. Use the exported niri rule or the supplied Lua window rule for Hyprland versions with Lua configuration. The compositor determines which capture paths are covered.
