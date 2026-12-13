# Mikado

**An unofficial, standalone native port of Shin Megami Tensei IV and Shin Megami Tensei IV: Apocalypse (USA) for dual-screen Android handhelds.**

Mikado turns your own legally obtained, decrypted copy of the game into native ARM64 code on your handheld: the game's
code is recompiled once, on the device, by [3dsrecomp](https://github.com/fearkov/3dsrecomp), and runs on the
[Zakuro](https://github.com/fearkov/zakuro) runtime with a Vulkan renderer and each screen on its own display. It is
built from [EmblemDS](https://github.com/teton-dev/EmblemDS) and [Zakuroishi](https://github.com/Sekyleky/Zakuroishi).

> **Status:** early development (v0.1). The APK builds and its host tests pass, and the author has tested it on an
> **AYN Thor Pro**: both games set up on the device and run. It has not been tested on any other device, and there has
> been no systematic compatibility testing yet, so this is not a compatibility claim: see
> [docs/TEST-PLAN.md](docs/TEST-PLAN.md) for what a full pass covers and
> [docs/FEASIBILITY-SMT4.md](docs/FEASIBILITY-SMT4.md) for what is verified and what still needs confirming.

Mikado contains **no game files, firmware, keys or game artwork**. You need your own decrypted copy of each game you
play. Mikado is not affiliated with or endorsed by Atlus, SEGA or Nintendo.

## Titles

| Title | Title ID | Region | File |
| --- | --- | --- | --- |
| Shin Megami Tensei IV | `00040000000E5C00` | USA | decrypted `.3ds`/`.cci` (or `.cia`), product code `CTR-P-AMXE` |
| Shin Megami Tensei IV: Apocalypse | `000400000019A200` | USA | decrypted `.3ds`/`.cci` (or `.cia`), product code `CTR-P-BG4E` |

Each title is one folder in [`titles/`](titles/README.md): a `title.toml` (identity, the expected file, native library,
features, options, default settings, art) and optional hand-written C overrides and patches to the generated code.
`android/scripts/gen-titles.py` generates the
Rust and Java registries from them; setup, the game list, the game page and About are generic, so a further title is
another folder (see [`titles/README.md`](titles/README.md)). One APK holds every title; each title's code is built on the
device when that title is set up.

## Requirements

| | |
| - | - |
| **Device** | 64-bit ARM, Android 11 or newer, Vulkan 1.3. Built for dual-screen handhelds such as the AYN Thor; tested on an AYN Thor Pro only. |
| **Game** | Your own decrypted copy (NCCH NoCrypto). Optional: its decrypted DLC `.cia`. |
| **Storage and memory** | The game's size plus about 1.5 GB free during setup; 6 GB of RAM or more (setup runs several compilers at once, as memory allows). |

## Use

1. Install the APK, open Mikado, choose your game file (and DLC), then **Set up**. Setup copies the game into the app
   and recompiles its code for the device; keep the app open and the device charging.
2. Press **Play**. **Back** in game opens the COMP menu: Terminal (save states and in-game saves), Burroughs (the
   performance monitor), Apps (resolution, HD textures; applied after a restart) and Cathedral (mods and texture packs,
   GPU driver, all settings).

Shin Megami Tensei IV also offers, in the COMP menu (Apps), optional **Macca, hero EXP, demon EXP and App Point
multipliers** (x2, x3, x5), **easy demon recruiting** and a **Law/Chaos alignment display**, ported from
[smt4-recomp](https://github.com/Invictus-potens/smt4-recomp) (see `titles/00040000000E5C00/NOTICE.md`). They are off
until chosen and need the game set up with this version once. Apocalypse has none of them: its code is a different build.

Saves, mods, texture packs, cheats and settings are kept per title ID.

## Building

On Windows, with the toolchain in [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) (Rust 1.95.0 GNU with `aarch64-linux-android`,
Android SDK build-tools 36.0.0 and platform `android-37.0`, NDK r27c, JDK 17, CMake 3.31.6, Python 3):

```powershell
python -I android/scripts/gen-titles.py
./android/scripts/build-windows.ps1 -Flavor mikado -Ndk <ndk> -CMake <cmake.exe> -JavaHome <jdk> -Sdk <sdk> -OutputDirectory <out>
```

The build checks the generated title registries, compiles the Rust core for arm64, packages the on-device compiler
(`android/kit/clang-kit.py`, Termux's LLVM 21.1.8) and signs with a key generated for Mikado in
`<out>/private-signing/` (never EmblemDS's or Zakuroishi's).

## Repository layout

| Path | What is there |
| --- | --- |
| `android/` | The Android app: Java frontend (`android/app`), Mikado's package and resources (`android/mikado`), the on-device compiler kit (`android/kit`), build scripts (`android/scripts`) |
| `crates/` | The Rust runtime (Zakuro: CPU, GPU, services) and Mikado's Android core, title registry and overlays |
| `titles/` | One folder per supported game: `title.toml`, optional C overrides and patches. [titles/README.md](titles/README.md) |
| `third_party/3dsrecomp/` | The pinned 3dsrecomp snapshot with Mikado's patches ([PATCHES.md](third_party/3dsrecomp/PATCHES.md)) |
| `docs/` | Mikado's documentation; the index is [docs/README.md](docs/README.md). Inherited Zakuroishi documents are in `docs/upstream/` |
| `scripts/` | Checks and helpers: `check-no-game-data.ps1`, `check-title-so.py`, `build-title-so.ps1`, `fetch-upstream.ps1` |
| `local/` | Git-ignored: your game, builds, saves and signing keys never leave it ([local/README.md](local/README.md)) |

## Security

See [SECURITY.md](SECURITY.md): what the app trusts, what it does not check, and the permissions it declares.

## Credits and licenses

MIT, as Zakuro, Zakuroishi and EmblemDS are (see [LICENSE](LICENSE), which keeps their copyright lines). Mikado is built
on:

- [Zakuro](https://github.com/fearkov/zakuro), the Nintendo 3DS runtime;
- [Zakuroishi](https://github.com/Sekyleky/Zakuroishi), its Android frontend;
- [EmblemDS](https://github.com/teton-dev/EmblemDS), the single-game Android port this project started from and whose
  multi-title pattern it follows;
- [3dsrecomp](https://github.com/fearkov/3dsrecomp), which recompiles the game's code (a patched snapshot is vendored in
  `third_party/3dsrecomp`, MIT as its manifest declares; its repository has no licence file, so the MIT text is
  added there as `third_party/3dsrecomp/LICENSE`);
- [smt4-recomp](https://github.com/Invictus-potens/smt4-recomp) (MIT), whose research into Shin Megami Tensei IV's code is
  the source of the multipliers, Easy Recruit and alignment display ([titles/00040000000E5C00/NOTICE.md](titles/00040000000E5C00/NOTICE.md));
- [LLVM/Clang](https://llvm.org/) as built for Android by [Termux](https://github.com/termux/termux-packages), the
  on-device compiler.

Every bundled library, its licence and its source is listed in
[`android/kit/THIRD_PARTY_NOTICES.md`](android/kit/THIRD_PARTY_NOTICES.md), which is also shipped in the app.

Upstream desktop compatibility reports are kept in [docs/upstream/COMPATIBILITY.md](docs/upstream/COMPATIBILITY.md) and
Zakuroishi's own documentation in [docs/upstream/](docs/upstream/); they describe that project, not Mikado.
