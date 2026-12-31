# Sources for v9.11.0

The release tag contains the matching WebToApp launcher and archive recipes. The release attachments contain no user project. Runtime packs retain upstream licenses where shipped. Additional notices are in THIRD_PARTY_NOTICES.txt. The repository license only covers original WebToApp contributions.

## Launcher build

The source for these launchers is in `desktop-shell/` at this tag. macOS targets Apple Silicon and macOS 11 or later. Linux targets x86-64 with GTK 3 and WebKitGTK 4.1. Windows uses the x86_64-pc-windows-gnullvm Rust target with LLVM-MinGW. The Windows build uses a local path override of rquickjs-sys 0.14.0 with the x86_64-pc-windows-gnu.rs bindings copied to x86_64-pc-windows-gnullvm.rs.

The following runtime packs, SDKs and compiler archives are unchanged from [v9.2.0](https://github.com/shiaho777/webtoapp-desktop-templates/releases/tag/v9.2.0).

## Runtimes

- Mozilla Gecko 162.0.3. Unbranded add-on development builds from the Mozilla release branch. [Source revision](https://hg.mozilla.org/releases/mozilla-release/rev/24bfa84fa959c34e1878d6e38632c9e7f2706421), [source archive](https://hg.mozilla.org/releases/mozilla-release/archive/24bfa84fa959c34e1878d6e38632c9e7f2706421.tar.bz2), [MPL 2.0](https://www.mozilla.org/MPL/2.0/). The packaging process extracts binaries and resources without patching browser code. See the portable source manifest for the upstream tasks and SHA-512 values.
- [Node.js 24.24.0](https://nodejs.org/dist/v24.24.0/) and npm packages listed in scripts/desktop/portable/package-lock.json.
- [CPython 3.12.16](https://www.python.org/downloads/source/) from [python-build-standalone 20261215](https://github.com/astral-sh/python-build-standalone/releases/tag/20261215) with target-specific PyPI package lists in scripts/desktop/portable.
- [PHP 8.4](https://www.php.net/releases/) from [Windows PHP](https://windows.php.net/downloads/releases/) and [static-php-cli](https://github.com/crazywhalecc/static-php-cli). Windows PHP 8.4.29 uses the NTS development kit. macOS and Linux use PHP 8.4.23 CLI. Native extensions depend on the runtime ABI and built-in extension support. PECL sources for redis, igbinary, msgpack, apcu and xdebug are listed in scripts/desktop/pecl_sources.py.
- [Go 1.27.5](https://go.dev/dl/#go1.27.5) includes Go sources and a target-native toolchain.
- [Godot 4.7.1](https://github.com/godotengine/godot/tree/4.7.1-stable) comes from the standard release builds. See the license and copyright files in each runtime.
- The Windows launcher uses [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) loader binaries from webview2-com-sys 0.39.1 and the LLVM-MinGW unwind runtime. The loader requires a system WebView2 runtime for the default engine.

## Cross-compilation

- [LLVM-MinGW 20261215](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261215), UCRT, x86-64 target.
- [Zig 0.14.1](https://ziglang.org/download/0.14.1/), libc and C++ headers. The Darwin C++ stub is built from [LLVM 19.1.7 ABI records](https://github.com/llvm/llvm-project/tree/llvmorg-19.1.7/libcxx/lib/abi).
- [Debian LLVM 19.1.7-3~deb12u1](https://deb.debian.org/debian/pool/main/l/llvm-toolchain-19/), [Debian PHP 8.4.29 development headers](https://deb.debian.org/debian/pool/main/p/php8.4/) and [Ubuntu glibc 2.39-0ubuntu8.12 source and build files](https://launchpad.net/ubuntu/+source/glibc/2.39-0ubuntu8.12). The SDK libraries are separate files and can be replaced when rebuilding the toolchain.
- Android host libraries come from Alpine 3.21 main. Each LLVM archive contains resource/packages.json with package names, upstream versions, license identifiers, package origins and SHA-256 values. The source build recipes below reference Alpine's corresponding patches and source tarballs. [Alpine distfiles](https://distfiles.alpinelinux.org/distfiles/v3.21/).

### Alpine recipes

- [clang19 19.1.4-r0](https://gitlab.alpinelinux.org/alpine/aports/-/tree/d231442d24a4fc805346691521933c7cc3c20fa1/main/clang19)
- [gcc 14.2.0-r4](https://gitlab.alpinelinux.org/alpine/aports/-/tree/1a03a2a9c9e77f1a07d48b6f6805e72c8c63c03f/main/gcc)
- [libffi 3.8.2-r0](https://gitlab.alpinelinux.org/alpine/aports/-/tree/427b75608d74f1379013bf70af44e64ee4c5e160/main/libffi)
- [libxml2 2.13.9-r2](https://gitlab.alpinelinux.org/alpine/aports/-/tree/a7de3e63cc8015474a4feadd8bb7c0ecc097b1fa/main/libxml2)
- [lld 19.1.4-r0](https://gitlab.alpinelinux.org/alpine/aports/-/tree/95b552e10b39a82481eeccb94ecc4c7f0b18471d/main/lld)
- [llvm19 19.1.4-r1](https://gitlab.alpinelinux.org/alpine/aports/-/tree/14cbf9f66aa84dae688360611937caac603f397b/main/llvm19)
- [musl 1.2.5-r12](https://gitlab.alpinelinux.org/alpine/aports/-/tree/5245849e14d213abe18d589b4b80d65793327940/main/musl)
- [scudo-malloc 19.1.4-r0](https://gitlab.alpinelinux.org/alpine/aports/-/tree/7cde4cb2168aad17076bee898f2c5dbb791174be/main/scudo-malloc)
- [xz 5.8.5-r0](https://gitlab.alpinelinux.org/alpine/aports/-/tree/72d3c0c786a88a31a62cecf20379a47242a4dbf3/main/xz)
- [zlib 1.4-r0](https://gitlab.alpinelinux.org/alpine/aports/-/tree/d3332621d44c2c4cf52e52217b16674db190212c/main/zlib)
- [zstd 1.6.0-r1](https://gitlab.alpinelinux.org/alpine/aports/-/tree/830652b9a76f070b8a2dd05979fe7e7475418a17/main/zstd)
