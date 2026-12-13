# Shin Megami Tensei IV: Apocalypse (USA) as Mikado's second title

Written 2026-12-13. Facts marked **Verified (local)** were read from the user's own decrypted copy: header fields, a
3dsrecomp analysis and build, and a headless desktop boot. Nothing of the game was copied into the repository; outputs
are in git-ignored `local/`.

## 1. How EmblemDS separates its titles (the pattern followed)

EmblemDS (`d823c69`) plays four Fire Emblem releases from **one APK, one build flavor and one runtime**:

- no per-game build variant or flavor dimension, and no per-game native module in the APK;
- a title list in Java (`EmblemGames.ALL`) and a matching identify function in Rust (`setup_game.rs`);
- per-title code in one crate (`exalt-mods`: overrides and layers chosen by `overrides(program_id)`);
- per-title data rows keyed by title ID in shared tables (`enhancements.txt`, `TONED`/`SQUEEZED`/`HELD`, `SHARED_DLC`,
  `backdrop.rs`'s art);
- a **separate `title.so` per title**, built on the device at that title's setup and installed under the title's own
  import;
- everything else per title by title ID (saves, imports, settings).

Mikado follows the same pattern. The title list moved from hand-written code to one `titles/<id>/title.toml` per title,
from which `gen-titles.py` generates both registries. Per-title C overrides live beside it in `titles/<id>/overrides/`.

## 2. What Apocalypse shares with SMT IV and what differs

| | SMT IV | SMT IV: Apocalypse | Status |
|---|---|---|---|
| Title ID | `00040000000E5C00` | **`000400000019A200`** | Verified (local), NCSD media ID and NCCH program ID |
| Product code | `CTR-P-AMXE` | **`CTR-P-BG4E`** | Verified (local) |
| Region | USA | USA | Verified (local) |
| Decrypted | NoCrypto | NoCrypto | Verified (local) |
| Dump layout | NCSD, partitions 0, 1, 7 | NCSD **2 GiB** (untrimmed), partitions 0, 1, **6**, 7; ExeFS 3.1 MB, RomFS 1.80 GB | Verified (local) |
| Program name in its code set | `sdds4` | `sdds4` | Verified (local, 3dsrecomp analysis): same engine lineage |
| CRO modules | 0 | 0 | Verified (local) |
| Code found by 3dsrecomp (`730fbac`) | 95.0%, 11,838 functions, 298 Thumb | 94.6%, **17,979** functions, **4,377 Thumb** | Verified (local) |
| Generated C, build time (desktop) | 143 files, ~5 min | **209 files**, ~5.3 min | Verified (local) |
| Native library (arm64, NDK r27c, `scripts/build-title-so.ps1`) | 68.8 MB, 114,595 entries, 145 C files (176 MB) | **99.9 MB, 177,072 entries, 211 C files (257 MB)**; ABI 8, gen 6, 16 KiB alignment, needs only libc/libm/libdl | Verified (local): `check-title-so.py` passes. Setup on the device compiles about 45% more C than for SMT IV |
| Headless boot (3,600 refreshes, buttons mashed) | Reached menus; 0.05–0.07% interpreted | Reached **title screen and main menu**; **0.17%** interpreted; 41 handles; 59 s of audio | Verified (local, desktop) |
| Services opened at boot | `APT:U`, `dsp::DSP`, `nim:aoc`, … | **`APT:A`** instead of `APT:U`, plus **`y2r:u`** (hardware YUV→RGB, used for video) | Verified (local). The rest of the list is the same |
| Unimplemented service commands at boot | `nim:aoc 0x0021x1` | none reported | Verified (local), first minute only |
| Engine version | `sdds4`, earlier build | `sdds4`, later build (more code, far more Thumb) | Lineage verified; the exact engine version is **Needs confirmation** (no version string read) |
| Audio | BCSTM/BCWAV through the DSP; works | DSP opened; 59 s of audio recorded at boot. Main menu has **Audio Settings** | Formats **Needs confirmation** (RomFS not listed) |
| Fonts | — | — | **Needs confirmation** (RomFS not listed) |
| Cutscenes | 26 `.moflex` (smt4-recomp) | Opens `y2r:u`, a different video path | **Needs confirmation**: play its opening and an in-game movie |
| DLC | `0004008C000E5C00` (your CIA is still encrypted) | Main menu has **Add-On Content**; no DLC file supplied | **Needs confirmation**: DLC title ID and whether it maps to its own unique ID |
| Cross-title save | — | Main menu has **Import SMTIV Save**: reads SMT IV's save data | **Needs confirmation** (see §4) |
| Update | v1.2.0 exists for SMT IV | Update data partitions 6 and 7 present in the cart image | Patch title **Needs confirmation** |
| Known compatibility issues | DSP-handle crash fixed in Zakuro v0.2.27; `APT:U` handle churn | None reported anywhere: no reference project has run it | **Needs confirmation**: play testing |
| Built-in enhancements (60 FPS, widescreen) | 60 FPS code (doubles speed, not offered) | none known | — |
| Overrides | candidates from smt4-recomp (at SMT IV addresses) | none; SMT IV's don't apply (different code) | — |

## 3. What the project changes for Apocalypse

| Area | Change |
|---|---|
| Title configuration | `titles/000400000019A200/title.toml`, `overrides/README.md` |
| Generated registries | `crates/titles/src/registry.rs`, `TitleRegistry.java`: two titles |
| Setup, picker, game page | No code change needed: they list and identify whatever the registry holds |
| About | New "About Mikado" row in the COMP menu's Cathedral section, listing every registry title and whether it's set up |
| Build | The single APK build includes both titles. `scripts/build-title-so.ps1` now builds `title.so` for any registry title on a PC |
| Tests | `crates/titles` two-title identification; `SetupIdentityCheck` Apocalypse entry and cross-title refusal |

## 4. What must be verified against your Apocalypse copy

1. **Setup on the Thor.** It copies the 2 GiB image, so it needs about 2 GB plus 1 GB free. It identifies the dump,
   compiles 209 C files with the on-device clang, and installs. Record the time and peak memory.
2. **Its Android `title.so` on a PC**: done. `scripts/build-title-so.ps1` built it in 347 s and `check-title-so.py`
   passes (`local/build/title-000400000019A200-20261213-135511/`). Not yet loaded on a device.
3. **Import SMTIV Save.**
   - How the game opens SMT IV's data: another title's save archive or shared extdata. Check by choosing it with SMT IV
     set up and saved.
   - Whether Zakuro's FS service resolves that archive to `files/savedata/00040000000E5C00/` (read-only), or fails.
   - Saves are separated by title ID on purpose; this is the one place a title is meant to read another's.
4. **Cutscenes and `y2r`**: the opening movie and one in-game movie play with sound and don't hang.
5. **Audio Settings** options and voice playback in the first scenes.
6. **Touch** on the second display: naming, and any touch-only menus.
7. **Add-On Content**: with a decrypted DLC CIA, whether it is found (`loader::is_dlc_of`) or needs a `SHARED_DLC` row.
8. **Update**: whether the cart's update partitions matter, or a separate decrypted update CIA exists and changes code.
9. **Game-list art**: RomFS paths for `[art]`, found with `backdrop.rs`'s ignored `real_pack_matches` and
   `real_textures` tests.

## 4a. First on-device setup: killed for memory (2026-12-13), fixed

- **What happened.** The app was killed by Android's low-memory killer midway through compiling Apocalypse
  (`mikado_killed_2026-12-13_140900.txt`). One clang process passed 3.1 GB mapped, and the system allocator (Scudo)
  reported its small size classes exhausted one after another.
- **Cause.** 3dsrecomp `730fbac` measured free memory only on `target_os = "linux"`. On Android that is
  `"android"`, so the compile scheduler had no memory budget and ran 8 clangs at once (one per core), biggest files
  first. SMT IV's 141 files fit; Apocalypse's 207 did not. Upstream HEAD has the same code.
- **Fix.** The fork now builds a patched copy of 3dsrecomp, `third_party/3dsrecomp` (see `PATCHES.md`):
  - free memory is read from `/proc/meminfo` on Android;
  - the per-byte estimate is 1400 on Android (from the log), 600 elsewhere.

  Compiles now start only while their estimate fits in `MemAvailable` minus 1 GB. Code generation, compiler flags and
  the library ABI are unchanged.
- **Effect.** Setup should finish instead of being killed. The largest files then compile a few at a time, so it can
  take longer than SMT IV's.
- **Not verified on the device yet.** APK `mikado-20261213-142012-d5a9ef70.apk`.

## 5. Untested

- Apocalypse on any Android device: setup, launch, rendering, audio, input and saves.
- Its arm64 `title.so`: built on the PC and checked against the host contract, but never loaded on a device, and not
  built by the on-device setup.
- Everything after its main menu: no gameplay, battles, cutscenes, DLC or the SMT IV save import.
- Both titles installed side by side on one device: picker switching and per-title settings in practice.
