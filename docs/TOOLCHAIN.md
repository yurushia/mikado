# Build and toolchain

Versions below are **read from the pinned reference repos** ([`docs/UPSTREAM-PINS.md`](UPSTREAM-PINS.md)). Where they disagree, both values are shown and the choice is marked. Nothing here has been installed or run yet.

## 1. Summary table

| Tool | EmblemDS (`d823c69`) | Zakuroishi (`9c6b1fb`) | zakuro / 3dsrecomp / smt4-recomp | This project (proposed) |
|---|---|---|---|---|
| **Rust** | `rust-toolchain.toml`: `stable`; `Cargo.toml:18` `rust-version = "1.95"`; scripts use `cargo +1.95.0` (`build-windows.ps1:118-119`) | `rust-version = "1.95"` (`Cargo.toml:20`); `1.95.0` (`android/scripts/inside.sh:12,19`; `android-ci.yml:19`) | zakuro `rust-version = "1.95"`; 3dsrecomp `rust-version = "1.88"`; smt4-recomp uses the Windows GNU toolchain (`stable-x86_64-pc-windows-gnu`) | **1.95.0** plus target `aarch64-linux-android` |
| **Rust target** | `aarch64-linux-android` | same (`inside.sh:19-20`) | — | `aarch64-linux-android` (arm64-v8a only) |
| **Android NDK** | **Conflict**: README `:165` and `THIRD_PARTY_NOTICES.md:14` say **r30**; `build-windows.ps1:26` defaults to `build/toolchain/android-ndk-r27c`; `Containerfile:3` `NDK_VERSION=r27c` | **r27c** (`Containerfile:3`); CI `27.2.12479018` (`android-ci.yml:20`) | — | **r27c (27.2.12479018)**, the scripted default in both. **Needs confirmation** which NDK built EmblemDS's published APKs. It matters because clang-kit copies the NDK sysroot into the APK. |
| **Android SDK platform** | `android-37.0`, build-tools `36.0.0` (`build-windows.ps1:7-8`); Containerfile 35 / 35.0.0 | Windows: build-tools 36.0.0, `android-37.0` (`docs/development.md:43`); Containerfile `SDK_PLATFORM=35`, `BUILD_TOOLS=35.0.0` (`:21-22`) | — | platform `android-37.0`, build-tools `36.0.0` (Windows script path) |
| **minSdk / targetSdk** | 30 / 35 (`android/exalt/AndroidManifest.xml:6`) | 30 / 35 (`android/app/src/main/AndroidManifest.xml:2`) | — | 30 / 35 |
| **cmdline-tools** | — | `11076708` (`Containerfile:18`) | — | same |
| **JDK** | Android Studio JBR by default (`build-windows.ps1:24`); `openjdk-17-jdk-headless` in Containerfile; `javac --release 11` (`:147`); `d8 --min-api 30` (`:150`) | JBR (observed 25.0.3, `docs/development.md:43-44`); Containerfile OpenJDK 17 | — | **JDK 17** (Temurin or the Android Studio JBR), with `javac --release 11` |
| **Gradle / AGP / Kotlin** | **None**: the APK is built with aapt2, javac, d8, zipalign and apksigner from PowerShell | **None** (`android/scripts/make_apk.sh:14-45`) | — | None (keep the upstream scripted build) |
| **CMake** | 3.31.6 (`build-windows.ps1:27`) | 3.31.6 (`docs/development.md:45`) | — | 3.31.6. **Needs confirmation** of which component needs it (likely `third_party/libadrenotools`). Check `build-windows.ps1` near line 27. |
| **Python** | Needed for `clang-kit.py` and `cart3ds.py` (`build-windows.ps1:160`, run with `python -I`) | — | — | Python 3.x. **Needs confirmation** of the minimum version. |
| **rustup** | — | `1.29.3` (`Containerfile:37`) | — | any current rustup |
| **Vulkan** | `android.hardware.vulkan.version 0x00403000` required (`android/exalt/AndroidManifest.xml:14`), `API_VERSION_1_3` (`zakuro-gpu/src/backend/vulkan.rs:268`) | `0x00403000` (`AndroidManifest.xml:7`) | zakuro desktop: Vulkan or OpenGL 3.3 | **Vulkan 1.3** on device |
| **Android OS** | 11+ (API 30), 64-bit ARM | same | — | same |
| **On-device clang** | Termux `clang`/`lld`/`libllvm`/`libcompiler-rt` **21.1.8-3** plus 7 dependency .debs, SHA-256-pinned (`android/exalt/clang-kit.py:29-42`) | not shipped | — | same kit |
| **3dsrecomp** | git rev `730fbac3b104a904d1a3d2faab8b3c903fad7a09` (`Cargo.toml:33`, `crates/zakuro-Cargo.toml:47`, `crates/zakuro/Cargo.toml:34`, `tools/build-title/Cargo.toml:8`) | same rev (`Cargo.toml:32`, `tools/build-title/Cargo.toml:8`) | smt4-recomp: `c3f21f9` (`tools/build/src/main.rs:32`) | `730fbac` (ABI 8 / gen 6), then evaluate HEAD `d143f2c` |
| **Zakuro core** | merged into the fork | merged upstream v0.2.32 (`c856685`) | smt4-recomp `Cargo.lock`: `d49a868` (v0.2.30); zakuro HEAD `14e5786` (v0.2.33) | the core as carried by EmblemDS |
| **FFmpeg** (optional) | 7.1.1 for HD movies (`android/scripts/build-ffmpeg.sh`, `-FFmpeg` flag) | — | — | Not needed initially |

## 1a. Installed and verified on this PC (2026-12-13)

| Tool | How | Check |
|---|---|---|
| rustup 1.29.3 | `winget install Rustlang.Rustup` | winget verified the installer hash |
| Rust 1.95.0 | `rustup toolchain install 1.95.0-x86_64-pc-windows-gnu`, set as default | `rustc 1.95.0 (59807616e 2026-04-14)` |
| C compiler (desktop) | existing MSYS2 UCRT64 gcc, `C:\msys64\ucrt64\bin` | built the 3dsrecomp output and Zakuro |
| NDK r27c | `https://dl.google.com/android/repository/android-ndk-r27c-windows.zip` into `local/build/toolchain/` | 781,511,249 bytes; SHA-1 `ac5f7762764b1f15341094e148ad4f847d050c38` and SHA-256 `27e49f11e0cee5800983d8af8f4acd5bf09987aa6f790d4439dda9f3643d2494`, both matching Zakuroishi `docs/development.md:71-73`; `Pkg.Revision = 27.2.12479018` |

| Rust target | `rustup target add --toolchain 1.95.0-x86_64-pc-windows-gnu aarch64-linux-android` | installed |
| JDK 17 | `winget install EclipseAdoptium.Temurin.17.JDK` gave 17.0.21 | winget verified the installer hash |
| CMake 3.31.6 | `cmake-3.31.6-windows-x86_64.zip` from Kitware's GitHub release into `local/build/toolchain/` | SHA-256 `d163cd3ab4959b0a53fa8988f2ddbd2e6c501658201e6a154386bad9dbe4f836`, matching Zakuroishi `docs/development.md:48-49` |
| Android cmdline-tools 11076708 | `commandlinetools-win-11076708_latest.zip` | 153,583,359 bytes; SHA-1 `3d2917302740f476999a091bc5558837c7a863c5`, matching Google's `repository2-3.xml` |
| SDK packages | `sdkmanager build-tools;36.0.0 platforms;android-37.0 platform-tools` into `local/build/toolchain/android-sdk`; the SDK licence was accepted by the user on 2026-12-13 | installed |

### Windows gotchas found while building

1. **Spaces in paths.** MinGW `dlltool` and `cmd`-run `.bat` tools (sdkmanager, d8, apksigner) fail on a path with a space in it (for example `C:\My Projects\...`). Pass every tool path in 8.3 form (`dir /x` shows it, e.g. `C:\MYPROJ~1\...`), or keep everything in a folder without spaces, and keep `CARGO_TARGET_DIR` free of spaces.
2. **The `1.95.0` toolchain name.** EmblemDS's script runs `cargo +1.95.0`. Run `rustup set default-host x86_64-pc-windows-gnu`, or that name resolves to the MSVC toolchain.
3. **JDK 17 source encoding.** `javac` reads sources as windows-1252 and fails on `Exalt.java:169`. Set `JAVA_TOOL_OPTIONS=-Dfile.encoding=UTF-8`, or use JDK 18+ (Android Studio's JBR), which defaults to UTF-8.
4. **Termux pool churn.** `libffi_3.8.2_aarch64.deb` returned 404 on 2026-12-13. The fork now pins `libffi_3.8.3` with SHA-256 `b02d4d1ce52c70c621f2c550d4b79b465b5ab4b89a0f29719657ccef946de73b`, taken from Termux's apt index `dists/stable/main/binary-aarch64/Packages` (38,160 bytes). The other 10 pins still resolved. Mirror the verified `.deb` files into `local/` so future builds don't depend on the pool.

## 2. Install checklist (Windows host)

1. **Rust:** `rustup toolchain install 1.95.0` and `rustup target add aarch64-linux-android --toolchain 1.95.0`.
2. **JDK 17:** install it and set `JAVA_HOME`.
3. **Android SDK** (cmdline-tools `11076708` or Android Studio): `platforms;android-37.0`, `build-tools;36.0.0`, `platform-tools`.
4. **Android NDK r27c** (`ndk;27.2.12479018`). EmblemDS's script expects it at `<repo>/build/toolchain/android-ndk-r27c` unless `-Ndk` is passed.
5. **CMake 3.31.6** and **Python 3**.
6. `scripts/check-toolchain.ps1` reports what is present. It only reads, and installs nothing.

## 3. How the reference build works (EmblemDS)

`android/scripts/build-windows.ps1 -Flavor exalt`:

1. `cargo +1.95.0 build --release --locked --target aarch64-linux-android -p zakuro-android --lib --features zakuro-gpu/vulkan` gives `libzakuro_android.so`. This crate includes `recomp3ds`, which runs in-process on the device.
2. `python -I android/exalt/clang-kit.py <ndk> <work>/kit <cache>` gives `lib/arm64-v8a/libexalt-clang.so`, `libexalt-ld-.so` and their dependencies, plus `assets/clang-kit.zip`.
3. aapt2 (manifest and res from `android/exalt`), javac (`--release 11`), d8 (`--min-api 30`), zipalign and apksigner. Signing uses `exaltds-release.p12` and `signing/lineage.bin`. This project needs **its own** keystore, kept under `local/signing/` (git-ignored).

On the device, the first-run setup:

1. copies the dump into app storage;
2. identifies the title (`setup_game.rs`);
3. writes the overrides;
4. runs `recomp3ds::build::build` using `libexalt-clang.so --target=aarch64-linux-android30 --sysroot=<kit>/sysroot -resource-dir=<kit>/lib/clang/21 --ld-path=<libs>/libexalt-ld-.so …`;
5. installs `title.so` read-only.

## 4. Licences that come with the toolchain

- LLVM/Clang/LLD: Apache-2.0 WITH LLVM-exception. libiconv: LGPL-2.1+. FFmpeg (if used): LGPL, shipped as dynamic libraries. EmblemDS lists these in `android/exalt/THIRD_PARTY_NOTICES.md`.
- That notices file has version mismatches with what `clang-kit.py` pins (libffi 3.8.1 vs 3.8.2, zstd 1.5.7 vs 1.6.0). Regenerate the notices from the actual pins for this project.
