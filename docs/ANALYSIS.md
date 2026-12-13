# Reference project analysis

Inspected 2026-12-13 from shallow clones at the commits in [`docs/UPSTREAM-PINS.md`](UPSTREAM-PINS.md). Paths are relative to each repo. Nothing was built or run. "Needs confirmation" marks anything not established from source.

## 1. What each project does, and how they relate

```
                fearkov/zakuro  (Rust HLE 3DS emulator: kernel, services, GPU, DSP, FS; desktop frontend)
                      │  crates: zakuro-core, -cpu, -gpu, -fs, -common, zakuro (desktop bin)
                      │
   fearkov/3dsrecomp ─┤  (static recompiler: ARM/Thumb/VFP → C → library; "recomp ABI")
                      │
        ┌─────────────┼──────────────────────────────┐
        ▼             ▼                              ▼
 Sekyleky/Zakuroishi   Invictus-potens/smt4-recomp    (other ports)
 Android frontend fork  SMT4-only PC program via
 of zakuro; loads a     `3dsrecomp port`: static link,
 PC-built title.so      overrides + text patches
        │
        ▼
 teton-dev/EmblemDS    single-purpose Android app (3 Fire Emblem titles), fork of Zakuroishi,
                       recompiles on device with Termux-built clang ("clang-kit")
                       ▲
 termux/termux-packages: build recipes for the prebuilt clang/lld/libllvm .debs EmblemDS ships
```

| Project | What it is | Evidence |
|---|---|---|
| **zakuro** | WIP HLE 3DS emulator in Rust. It runs AOT code from 3dsrecomp, with an interpreter for anything not covered. Desktop only (Windows, Linux, macOS). MIT. v0.2.33. | `README.md`; `Cargo.toml:13,15` |
| **3dsrecomp** (crate `recomp3ds`) | Static recompiler. It reads a decrypted dump, finds functions in the ExeFS `.code` and CRO modules, and emits C. `build` produces a shared library and `port` produces a statically linked program. Also offers `analyze` and `verify`, and supports hand-written C overrides. | `README.md`; `docs/interface.md`; `docs/port.md`; `docs/overrides.md` |
| **Zakuroishi** | "Experimental Nintendo 3DS emulator for Android" built for dual-screen handhelds. A fork of zakuro that merges upstream v0.2.32. Adds the `zakuro-android` cdylib, a Java app packaged without Gradle, dual-display routing, AAudio, and per-game settings. Game code is a `title.so` **built on a PC** with `tools/build-title`. | `README.md`; `crates/zakuro-Cargo.toml:8-10` |
| **EmblemDS** | A fork of Zakuroishi as a **single-purpose app** for three Fire Emblem titles. It adds a build flavor `exalt`, a setup flow that imports the user's dump and **recompiles on device**, and the `exalt-mods` crate of per-title overrides and mods. Also: HD movies, a game picker and an updater. | `README.md`; `android/scripts/build-windows.ps1:10,56-58` |
| **smt4-recomp** | SMT4 (USA) as a native **PC** program (`3dsrecomp port` plus Zakuro). Adds overrides (multipliers, widescreen, Easy Recruit), text patches to generated C, cheats, an asset extractor and a launcher. Beta, with 15+ hours played. Added at the user's request. | `README.md`; `docs/PROGRESS.md`; `tools/build/src/main.rs:29-32` |
| **termux-packages** | Build recipes for Termux. Its `libllvm` recipe (with `clang`, `lld` and `libcompiler-rt` subpackages) produces the aarch64-android clang that EmblemDS ships. | `packages/libllvm/build.sh:7-8`; `packages/libllvm/*.subpackage.sh` |

## 2. Runtime, recompilation, frontend

| Role | Provider |
|---|---|
| **3DS runtime** (kernel, services, GPU, DSP, FS, interpreter) | **zakuro**: crates `zakuro-core`, `zakuro-cpu`, `zakuro-gpu`, `zakuro-fs`, `zakuro-common`. Zakuroishi and EmblemDS carry modified copies of these crates. |
| **AOT recompilation** | **3dsrecomp**: on desktop (`3dsrecomp build/port`), PC-side for Android (Zakuroishi `tools/build-title`), and on device (EmblemDS `crates/zakuro-android/src/setup.rs:179-200` calls `recomp3ds::build::build` in-process). |
| **Android frontend** | **Zakuroishi**: `crates/zakuro-android`, `android/`. **EmblemDS** extends it into a single-purpose app. |
| **On-device C compiler** | **Termux** `clang`/`lld`/`libllvm` 21.1.8-3 .debs, repackaged by EmblemDS `android/exalt/clang-kit.py` |

## 3. EmblemDS or Zakuroishi as the base for a single-game port?

**Recommendation: EmblemDS**, with its Fire Emblem content removed. Keep Zakuroishi as the reference for its verification and native-library docs.

| Need | Zakuroishi | EmblemDS |
|---|---|---|
| Product shape: an app for specific titles, not a ROM loader | General emulator with a library UI | **A title-locked app**: `setup_game.rs:6-50` `identify()` refuses unknown titles; `EmblemGames.java:63-74` |
| Builds game code without a PC | No: "The APK does not compile games on your handheld" (`README.md`) | **Yes**: clang-kit plus in-process `recomp3ds::build` (`setup.rs:153-210`) |
| Per-title C overrides at build time (SMT4 needs these) | `build-title` has no overrides argument (`tools/build-title/src/main.rs`) | **Yes**: `exalt_mods::overrides(program_id)` is written to a folder and passed as `Options.overrides` (`setup.rs:153-192`; `exalt-mods/src/lib.rs:88-95`) |
| Separate app ID and branding | Single app ID | Flavor mechanism: app ID, manifest and res dir, signing (`build-windows.ps1:10,55-58,134-209`) |
| 3dsrecomp pin | `730fbac` (ABI 8, gen 6) | `730fbac`, same |
| Docs and verification records | **Extensive** (`docs/native-library.md`, `docs/testing.md`) | README-level |
| Extra code to remove | Little | Fire Emblem features: `exalt-mods` (Recall Fate, feet, Bonus Box), `recall.rs`, FE entries in `enhancements.txt`, `backdrop.rs`, FE branding and signing |

The deciding factors are on-device compile and build-time overrides. Without them, every user needs a PC with Rust and the NDK, which the brief rules out ("standalone application"). The cost is removing the FE-specific code, which §5 and [`TITLE-INTEGRATION.md`](TITLE-INTEGRATION.md) list.

Two details to account for: EmblemDS's history is a merge branch (`fates-se`), and its README and notices say NDK r30 while its scripts default to r27c (see TOOLCHAIN).

## 4. 3dsrecomp input and output

**Input** (`src/rom.rs:1, 268-323`): a **decrypted** NCSD cart image (`.3ds`/`.cci`), `.cia` or bare `.cxi`.

- It reads the NCCH header, the exheader (code-set layout), ExeFS `.code` (LZ-decompressed, `rom.rs:385`) and RomFS (for CROs).
- It refuses encrypted dumps, and update or DLC CIAs given as the game (`rom.rs:235-236, 290-318`).
- Optional inputs: `--overrides <file|dir>` (hand-written C), `hints.txt` (function starts), and mods (`code.bin`/`.ips`/`.bps`, `exheader.bin`) for code-changing mods.

**Output of `build <rom> <dir>`** (`docs/interface.md`, "What build writes"):

- `recomp.h`, `entries.c`, one header per program, `code000.c`, `code001.c`, …
- `<PROGRAM_ID>.so`: 16 uppercase hex digits (`.dll` on Windows, `.dylib` on macOS)
- Exported symbols: `recomp_abi`, `recomp_generation`, `recomp_entry_count`, `recomp_entries[]` (address with the Thumb bit, plus a code pointer), `recomp_module_count`, `recomp_modules[]`, `recomp_origins[]` (hashes of the source code ranges) and optionally `recomp_natives`.
- Compiler flags: `-O2 -ffp-contract=off -fno-math-errno -w` (`src/compile.rs:12` at `730fbac`). `-ffp-contract=off` is required: FMA fusion changes rounding.
- Default install: `~/.local/share/3dsrecomp/<title id>.so` or `%APPDATA%\3dsrecomp\<title id>.dll`.

**Output of `port <rom> <dir>`** (`docs/port.md`): `code/` (C plus `librecomp.a`), and `Cargo.toml`, `build.rs` and `src/main.rs`, which call `zakuro::Linked::new(title_id, recomp_abi, entries, …)` (smt4-recomp `src/main.rs:62-72`).

**ABI history** (`abi/src/lib.rs`, `docs/interface.md`):

| Commit | Date | ABI | Generation | Used by |
|---|---|---|---|---|
| `c3f21f9` | 2026-10-09 | 4 | 3 | smt4-recomp `tools/build/src/main.rs:32` |
| `730fbac` | 2026-11-14 | 8 | 6 | Zakuroishi and EmblemDS (`Cargo.toml:32/33`, `tools/build-title/Cargo.toml:8`) |
| `d143f2c` | 2026-11-24 | 8 | 6 | upstream HEAD (2 commits after `730fbac`) |

Hosts written for ABI 8 run code made for ABI 4 to 8 (`docs/interface.md`; Zakuroishi `NativeLibrary.java:12`). Zakuroishi rejects any library exporting `recomp_fastmem`, which is Pocket Native's incompatible "ABI 5" (`NativeLibrary.java:26-29`; `docs/native-library.md:44-55`).

## 5. Zakuroishi: generic emulator code vs game-specific integration

| Area | Class | Notes |
|---|---|---|
| `crates/zakuro-common`, `-fs`, `-cpu`, `-gpu`, `-core` | Generic emulator (from upstream, with Android-related changes) | No title-gated code paths found (agent grep, spot-checked) |
| `crates/zakuro-core/src/enhancements.txt` | **Game-specific data** | Built-in AR-style codes per title. SMT4 USA has a 60 FPS code at `:34-36` |
| `crates/zakuro` | Generic desktop frontend | Not used on Android |
| `crates/zakuro-android` | Generic Android host | Bridge, audio, geometry, input, storage |
| `tools/build-title` | Generic PC-side title builder | Pinned 3dsrecomp |
| `android/` (Java app, scripts, `third_party/libadrenotools`, `lsfg`) | Generic Android frontend | |
| `COMPATIBILITY.md` | Game-specific data | Inherited from upstream desktop. SMT4 is not listed. |
| Tests under `android/app/tests`, `settingshosttests` | Fixtures | Title IDs used as test data only |

In **EmblemDS**, the game-specific integration lives in: `crates/exalt-mods/` (overrides and mods), `zakuro-android/src/{setup_game,recall,backdrop}.rs`, `zakuro-core/src/enhancements.{txt,rs}` (`TONED`, `SQUEEZED`, `HELD`), `zakuro-core/src/loader.rs:50` (`SHARED_DLC`) and `android/.../EmblemGames.java`. Generic additions worth keeping: `setup.rs` (on-device build), `movie.rs`/`movie_codec.rs` (any `.moflex`), `smdh.rs`, `recompile_changes.rs` and `pro_controller.rs`.

## 6. The role of termux-packages

- EmblemDS does **not** build Termux packages. `android/exalt/clang-kit.py:29-42` downloads 11 prebuilt aarch64 `.deb` files from `https://packages.termux.dev/apt/termux-main/pool/main/`, each pinned by SHA-256:
  - `clang`, `lld`, `libllvm`, `libcompiler-rt` (all `21.1.8-3`)
  - `libc++_30`, `libxml2_2.15.4-1`, `zlib_1.4`, `libffi_3.8.2`, `zstd_1.6.0`, `libandroid-glob_0.6-3`, `libiconv_1.19.1`
- clang-kit renames the binaries to `lib*.so` (`libexalt-clang.so`, `libexalt-ld-.so`) so Android installs them executable under `nativeLibraryDir`. It byte-patches the sonames and zips the clang resource headers, compiler-rt builtins and an **NDK** API-30 sysroot (taken from the NDK passed in, `clang-kit.py:105-135`) into `assets/clang-kit.zip`.
- termux-packages is the **provenance** of those binaries: `packages/libllvm/build.sh:7-8` (`21.1.8`, revision 3 at Termux HEAD `577662b`, matching the `-3` .debs), with `clang.subpackage.sh`, `lld.subpackage.sh` and `libcompiler-rt.subpackage.sh`. Termux targets NDK r30 (`scripts/properties.sh:308`).
- It is **not** needed for building the APK or the Rust core. Those use the Android NDK on the PC. It would be needed only to rebuild clang from source, for example to audit it or to change its install prefix instead of byte-patching.
- **Needs confirmation:** that the packages pool still serves the exact pinned `.deb` versions. Termux removes old versions from the pool. Check: `python -I android/exalt/clang-kit.py <ndk> <out> <cache>` must succeed with all SHA-256 checks passing. If it fails, mirror the verified `.deb` files into `local/` (git-ignored).

## 7. Adding a new title to the recompilation flow

| Item | What it is |
|---|---|
| **Title ID** | The 64-bit program ID from the NCCH header (`0x118`). SMT4 USA is `00040000000E5C00`. Region variants are separate titles with different code addresses. |
| **File layout (input)** | A decrypted `.3ds`/`.cci`/`.cia`/`.cxi` with NoCrypto set. Updates (`0004000E…`) and DLC (`0004008C…`) are separate decrypted CIAs placed next to the game (Zakuro). |
| **File layout (on device)**, from Zakuroishi `docs/android.md:500-512` and `GameImport.java:180-207` | `files/imports/<TITLE_ID>.active`; `files/imports/<UUID>/game/game.3ds`; `files/imports/<UUID>/code/title.so` (read-only); `files/imports/<UUID>/data/{mods,cheats,states}/<TITLE_ID>/`; `files/savedata/<TITLE_ID>/user/` |
| **Native library ABI** | arm64 ELF shared object built with `--target=aarch64-linux-android30 -fPIC -fvisibility=hidden -Wl,-z,max-page-size=16384 -Wl,--no-undefined -Wl,--no-as-needed -lm`, plus 3dsrecomp's own `-O2 -ffp-contract=off -fno-math-errno -w`. `recomp_abi` must be 4–8, and `recomp_fastmem` must not be exported. Generation below 6 is flagged as outdated. |
| **Per-game settings** | Zakuroishi and EmblemDS: SharedPreferences `"games"`, keys `<ID>.<setting>` and `<ID>.advanced.<key>`, inheriting from `0000000000000000` (`GameSettings.java:196, 213-231, 268-297`). Export format `{"format":"zakuroishi-settings","version":1,...}` (`SettingsTransfer.java`). |
| **Built-in enhancements** | An `= <ID> <name>` block in `zakuro-core/src/enhancements.txt`. Codes are per build (`rev0`, or `update X.Y`; `enhancements.rs:24-29`). |
| **Overrides** | C files (3dsrecomp `docs/overrides.md`). In EmblemDS they're returned by `exalt_mods::overrides(program_id)`. |
| **Compatibility work for SMT4** | Port smt4-recomp's overrides (`multipliers.c`, `recruit.c`, `widescreen.c`) and `patch.rs` text patches from gen-3 to gen-6 output, or drop them for the first boot. Resolve `smt4_log_override` under `--no-undefined`. Confirm touch on the second display for the naming screen. See [`FEASIBILITY-SMT4.md`](FEASIBILITY-SMT4.md). |
| **EmblemDS code checklist** | See [`TITLE-INTEGRATION.md`](TITLE-INTEGRATION.md) |
