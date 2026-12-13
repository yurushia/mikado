# Shin Megami Tensei IV (USA): compatibility and feasibility

Status key used in this document:

- **Verified (local)**: read from the user's own dump headers on 2026-12-13 (header fields only, no content copied).
- **Verified (repo)**: stated in a pinned reference repository, with file and line.
- **Needs confirmation**: not established. The exact check is given.

## 1. Identity

| Field | Value | Status |
|---|---|---|
| Title | Shin Megami Tensei IV | |
| Region | USA (North America) | Verified (local): product code ends in `E` |
| Title ID / program ID | `00040000000E5C00` | Verified (local): NCSD media ID and NCCH program ID; Verified (repo): `smt4-recomp/tools/build/src/main.rs:29`, `Zakuroishi/crates/zakuro-core/src/enhancements.txt:34` |
| Product code | `CTR-P-AMXE` | Verified (local), NCCH header `0x150` |
| Update title ID | `0004000E000E5C00`, title version 1056 (v1.2.0) | Verified (local), TMD of the update CIA |
| DLC title ID | `0004008C000E5C00`, TMD version 16, 18 contents | Verified (local), TMD of the DLC CIA |
| Other regions | Not supported: smt4-recomp refuses any title other than USA, because "the code differs between regions" (`smt4-recomp/README.md`, Troubleshooting) | Verified (repo) |

## 2. Expected decrypted file format

The input the toolchain needs is a **decrypted** dump. 3dsrecomp's ROM reader (`3dsrecomp/src/rom.rs:1, 277-296`) accepts:

- an NCSD cart image (`.3ds` / `.cci`), where the executable is partition 0;
- a `.cia`, where the executable is content 0. It rejects update CIAs (`0004000E`) and DLC CIAs (`0004008C`) as the "game" input (`rom.rs:235-236`);
- a bare `.cxi`.

It requires the NCCH **NoCrypto** flag (`flags[7] & 0x04`), or a readable ExeFS `.code`. Otherwise it fails with "the dump is encrypted".

What the user's files contain (header fields only):

| File (your own dump, kept outside this repository) | Container | NCCH NoCrypto | Usable as is |
|---|---|---|---|
| `Shin Megami Tensei IV (USA).cci` | NCSD, partitions 0, 1, 7. Partition 0: ExeFS 2,402,304 B, RomFS 1,873,268,736 B | **yes** | **Yes**, as the base game for 3dsrecomp, Zakuro and smt4-recomp |
| `... (Update) ENC.cia` | CIA, TMD content 0 not title-key encrypted | **no** (NCCH still encrypted) | **No**. Zakuro needs updates decrypted (`zakuro/README.md`, updates and DLC paragraph). |
| `... DLC (USA) ENC.cia` | CIA, 18 contents | **no** (NCCH still encrypted) | **No**, for the same reason |

Getting decrypted copies of the update and DLC is out of scope for this repository (no decryption tools are included). smt4-recomp says to decrypt "your own cartridge with GodMode9" (`smt4-recomp/README.md`, Troubleshooting).

**Needs confirmation: is the base cart enough?** smt4-recomp builds from the base `.3ds`/`.cci` only. Its builder takes a single ROM path, and a grep of `tools/build/src/main.rs` and `src/*.rs` finds no update or DLC handling (the only `update` hits are SHA-256 calls). The 15-hour test was therefore on base-cart code, presumably without the update. Check: ask upstream or test with the decrypted update next to the ROM, and decide whether update 1.2.0 matters for this port. If the update replaces code, 3dsrecomp would have to be run on the updated code: Zakuro "uses" an update placed next to the game, and code it changed runs interpreted until it is recompiled (`zakuro/README.md`).

## 3. Proven state on other hosts (not Android)

| Fact | Source |
|---|---|
| A native Windows build exists: `3dsrecomp port` plus Zakuro, "Played from a new game for more than 15 hours with no crash" (beta) | `smt4-recomp/README.md`, `docs/PROGRESS.md` |
| `3dsrecomp analyze`: 95.1% of code found, 12,269 functions, 114,697 entry points; the first library build wrote 194 MiB of C in 170 chunks, ~25 min on a desktop | `smt4-recomp/docs/PROGRESS.md` |
| Boots to the title screen and menus over Vulkan | `smt4-recomp/docs/PROGRESS.md` |
| A crash after naming the character (DSP reload, `GetSemaphoreEventHandle` reused a closed handle) was fixed in Zakuro v0.2.27 | `smt4-recomp/docs/PROGRESS.md`, zakuro#15 |
| SMT4 is **not** in Zakuro's, Zakuroishi's or EmblemDS's `COMPATIBILITY.md` | grep, 2026-12-13 |
| Zakuro's built-in enhancements include a 60 FPS code for this title, which doubles game speed | `Zakuroishi/crates/zakuro-core/src/enhancements.txt:34-36` |
| smt4-recomp pins 3dsrecomp `c3f21f9` (ABI 4, generation 3) and Zakuro `d49a868` (v0.2.30, via its Cargo.lock) | `smt4-recomp/tools/build/src/main.rs:32`, `Cargo.lock` |

**Nothing has run on Android.** No repository records SMT4 on an Android device.

## 4. 3DS features the game relies on

| Feature | Evidence | Port impact |
|---|---|---|
| Two screens: top for the 3D scene, bottom for map, menus and status | `smt4-recomp/docs/ENHANCEMENTS.md` §1 | AYN Thor has two physical displays; Zakuroishi routes the bottom screen to the second display with `Presentation` (`Game.java:26-56`, `geometry.rs:5-20`). Needs device verification. |
| Touch input on the bottom screen: "a few touch-specific UI bits (naming, the Gauntlet Hunt log)" | `smt4-recomp/docs/ENHANCEMENTS.md` §1 | Naming at new game is **required** to progress. The Thor's bottom display must deliver touch mapped to 320×240 (`bridge.rs:167-182, 259-275`). |
| DSP audio: BCSTM music, BCWAV sound effects and voices, DSP-ADPCM | `smt4-recomp/docs/ASSETS.md` | Zakuroishi outputs through AAudio (`crates/zakuro-android/src/audio.rs`). The DSP unload/reload on scene changes already crashed Zakuro once (fixed v0.2.27). Test scene transitions. |
| Mobiclip `.moflex` stereoscopic video for animated cutscenes (26 files) | `smt4-recomp/docs/ASSETS.md` | **Needs confirmation**: whether Zakuro decodes these in the game's own player code (recompiled ARM) or relies on hardware or a service. Check by playing the opening cutscene in desktop Zakuro or smt4-recomp. |
| Stereoscopic 3D | `.moflex` files are named `(3d)` | Not needed on Android; mono output is fine. |
| Save data | `smt4-recomp/docs/ALIGNMENT.md`, `MULTIPLIERS.md` | On Android, saves are at `files/savedata/<TITLE_ID>/user/` (Zakuroishi `docs/android.md:500-512`). **Needs confirmation**: whether SMT4 uses extdata as well as save data. Check: list the archives Zakuro opens on boot (Zakuro FS service log). |
| CRO modules | `3dsrecomp analyze` @`730fbac` on the user's dump, 2026-12-13: **0 modules** | Verified (local). All code is in the ExeFS `.code`, so no module base handling is needed. |
| Frame-rate-tied logic (30 fps) | `smt4-recomp/README.md` (60 FPS cheat warning) | Don't enable 60 FPS by default. Frame generation in Zakuroishi only changes presentation. |
| Repeated `srv:GetServiceHandle("APT:U")`, ~650 times in 30 s at boot; possible handle leak | `smt4-recomp/docs/PROGRESS.md` | Stability risk for long Android sessions. The soak test in the test plan covers it. |
| Camera, gyro, StreetPass, SpotPass, microphone | Not observed in any source | **Needs confirmation**. Check the exheader service access list (`3dsrecomp`/Zakuro loader log) for `cam:`, `mic:`, `cecd:`, `boss:`. |

## 5. Likely blockers and risks

| # | Risk | Severity | Why |
|---|---|---|---|
| R1 | **3dsrecomp version drift.** smt4-recomp's overrides and its text patches were made for 3dsrecomp `c3f21f9` (ABI 4, gen 3). Zakuroishi's Android builder pins `730fbac` (ABI 8, gen 6), and 3dsrecomp HEAD is `d143f2c` (ABI 8, gen 6, 2 commits later). `patch.rs` anchors on `/* ADDR WORD */` comments and fails loudly if they're gone. | High | The Android host accepts ABI 4–8, so a gen-3 build may load. But Zakuroishi's `build-title` (pinned `730fbac`) does not take `--overrides`, and it is unknown whether `patch.rs` still applies to gen-6 output. |
| R2 | **Linking model.** smt4-recomp uses `3dsrecomp port` (static link, `zakuro::Linked::new`). Zakuroishi and EmblemDS load a `title.so` at runtime. Either choice works for a single-game app, but the overrides need `smt4_log_override` exported by the host (`smt4-recomp/src/main.rs:21`). A `title.so` built with `--no-undefined` (Zakuroishi `tools/build-title/src/main.rs:24-27`) would fail to link if that symbol is unresolved. | Medium | Decide whether to drop the logging hook or provide it. |
| R3 | **Build size and time on device.** 194 MiB of C and ~25 min on a desktop CPU. EmblemDS compiles on device in 5–8 min per game, but its games may be smaller. | Medium | **Needs confirmation**: time an on-device or PC NDK build; check RAM peak against the Thor's memory. |
| R4 | **Touch on the second display** (naming screen) | Medium | Zakuroishi implements second-display touch, but records device verification as pending (`Zakuroishi/README.md`, "Current scope"). |
| R5 | **Update and DLC are still encrypted** | Low (blocks only if the update is needed) | See §2. |
| R6 | **Mobiclip cutscenes** | Unknown | See §4. |
| R7 | **Zakuro core drift.** smt4-recomp is tested on Zakuro 0.2.30. Zakuroishi merges upstream 0.2.32 (`c856685`, per its README). | Low | Newer is ahead of 0.2.27 (the fix SMT4 needs). |

## 5a. Desktop baseline (2026-12-13, Windows, Ryzen 7 5800X3D, 32 GB)

| Check | Result |
|---|---|
| 3dsrecomp `730fbac` built with Rust 1.95.0 GNU | OK |
| `analyze` | 0 modules; 95.0% code found; 11,838 functions (smt4-recomp recorded 12,269 at `c3f21f9`); 3,535 indirect branches; 378 svc; 218 dead ends |
| `build` with MSYS2 UCRT64 gcc | OK: 143 C chunks, `00040000000E5C00.dll` 69 MB, 306 s total, 306 MB of output in `local/build/` |
| smt4-recomp `patch.rs` anchors and `old` text in gen-6 output | **5 of 5 apply** (each anchor in exactly one file, expected text exactly once after it). Runtime behaviour of the patched code is not tested. |
| Desktop Zakuro `14e5786` (v0.2.33, itself locked to 3dsrecomp `730fbac`) built with Rust 1.95.0 GNU | OK. MinGW `dlltool` fails on paths with spaces, so build through the 8.3 short path. |
| Headless boot, no input (`zakuro-core` example `boot`, `ZAKURO_RECOMPILED=<dll>`, 3,600 frames) | **Completed** in 19.5 s (faster than real time), **0.07% interpreted**, 38 kernel handles, 0 modules. It stops at the first-run "This will initialize the save data" prompt (waiting for A). Audio silent while waiting. |
| Headless boot, buttons mashed to frame 1,500, 6,000 frames | **Completed**, 0.05% interpreted, 39 handles, 99 s of audio with sound in 71 of them (peak 21,886). It reached the in-game menus and stopped on an "Internet connection is required… Continue?" Yes/No prompt (bottom-screen menu). It did not reach New Game or naming. |
| Services the game opened | `APT:U ac:u am:app cfg:u dsp::DSP fs:USER gsp::Gpu hid:USER ndm:u nim:aoc ptm:u`. **No `cam:`, `mic:`, `cecd:` or `boss:`** in these runs. One missing command reported: `nim:aoc 0x0021x1` (the DLC / online check). |

| **Android `title.so`** (Zakuroishi `zakuro-build-title` @`9c6b1fb`, 3dsrecomp `730fbac`, NDK r27c 27.2.12479018, no overrides) | Built in 128 s: 145 C files (176 MB), `title.so` 68.8 MB. `scripts/check-title-so.py`: **meets the host contract**. AArch64 `ET_DYN`, `recomp_abi` 8, generation 6, 114,595 entries, 0 modules, PT_LOAD alignment 16384, needs `libm`/`libdl`/`libc`, 3 undefined symbols (`__cxa_atexit`, `__cxa_finalize`, `__register_atfork`), no `recomp_fastmem`. Not yet loaded on a device. |

Evidence (screens, WAVs, logs) is in `local/test-data/baseline/`, which is git-ignored.

R1 is reduced: the patches still apply textually on gen 6, and the gen-6 library boots with almost no interpretation. Still open: whether the overrides compile and behave on gen 6, a scripted path to New Game, the naming screen (touch) and the first battle, and the `nim:aoc` command, which may matter for the DLC menu.

## 6. Feasibility verdict

**Feasible, with caveats.** The hard part has been shown on PC: SMT4 USA runs through 3dsrecomp plus Zakuro for 15+ hours. Zakuroishi and EmblemDS have shown the Android side (Vulkan renderer, dual display, AAudio, runtime-loaded `title.so`, on-device clang) for other titles. No one has combined the two on Android. R1 and R2 are the first technical gates.
