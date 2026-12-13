# Test plan: SMT4 (USA) native Android build

Target device: AYN Thor (Snapdragon 8 Gen 2, two displays). Secondary: any arm64-v8a device with Android 11+ (API 30) and Vulkan 1.3. These come from the reference projects' requirements (Zakuroishi `AndroidManifest.xml:2,7`, EmblemDS `README.md` Requirements).

Every run is recorded in `local/test-data/runs/<date>-<build>/`, which is git-ignored. Each record holds: the APK version and commit, the title library's ABI and generation and its SHA-256, the dump's title ID and SHA-256 (the hash only, never the file), the device, Android build, GPU driver, settings export, `adb logcat` for the app's processes, and screenshots. Screenshots are game output and are never committed.

Earlier tests of other Zakuro-based software are not results for this build. Zakuroishi `docs/testing.md` separates "what actually ran" from claims, and this plan follows the same rule.

## 0. Preconditions (gate before any device test)

| ID | Check | Pass |
|---|---|---|
| P1 | `scripts/check-no-game-data.ps1` on the repo | Exit 0. No ROM, ExeFS, RomFS, generated C or `.so` is tracked. |
| P2 | Dump header | Title ID `00040000000E5C00`, NoCrypto set, product `CTR-P-AMXE` |
| P3 | Title library | arm64 ELF; exports `recomp_abi` (4–8), `recomp_entries`, `recomp_entry_count`, `recomp_modules`, `recomp_module_count`; no `recomp_fastmem`. These are the same rules as Zakuroishi `NativeLibrary.java:12-29, 86-94`. |
| P4 | Desktop baseline | The same 3dsrecomp revision and overrides boot SMT4 on desktop Zakuro to the title screen. This separates Android problems from recompilation problems. |

## 1. Boot

| ID | Step | Pass | Fail evidence to keep |
|---|---|---|---|
| B1 | Cold start from the launcher | Reaches the publisher and developer logos in under 30 s | logcat, tombstone |
| B2 | Interpreter share at boot | Logged interpreted-instruction share under 1%. 3dsrecomp reports ~0.2% for its tested titles (`3dsrecomp/README.md`); SMT4 coverage is 95.1% found (`smt4-recomp/docs/PROGRESS.md`). | Interpreter-miss list Zakuro writes |
| B3 | Wrong title guard | A different dump is refused, or runs interpreted with a clear message, never with SMT4 code | logcat |
| B4 | Encrypted dump | A clear "encrypted" error, no crash | logcat |

## 2. Title screen and new game

| ID | Step | Pass |
|---|---|---|
| T1 | Opening movie (Mobiclip) plays or is skippable | Video and audio both play; no hang |
| T2 | Title screen renders on the top display; bottom display shows the bottom screen | Correct display routing on Thor |
| T3 | New Game, then the naming screen **by touch** on the bottom display | Name entered and confirmed. This is required to progress (`smt4-recomp/docs/ENHANCEMENTS.md`). |
| T4 | Past naming into the first gameplay scene | No fatal error. This is the point of the Zakuro v0.2.27 DSP-handle crash (`smt4-recomp/docs/PROGRESS.md`). |

## 3. Save creation and persistence

| ID | Step | Pass |
|---|---|---|
| S1 | First in-game save | Save written under the app's per-title save path (Zakuroishi convention `files/savedata/00040000000E5C00/user/`) |
| S2 | Force-stop, relaunch, Continue | Save loads with the same location, Macca and party |
| S3 | Save state, then load state | Restores; note the interpreter warm-up described in `smt4-recomp/docs/PROGRESS.md` ("Running from a save state") |
| S4 | App update over the installed build (same signing key) | Saves survive |
| S5 | Export or backup of the save, re-import on a clean install | Matches |
| S6 | Storage full, simulated | Save fails gracefully; no corruption of the previous save |

## 4. Audio

| ID | Step | Pass |
|---|---|---|
| A1 | Title music | Plays at the correct pitch and tempo, without crackle |
| A2 | Voice clip in the first cutscene | Plays in sync |
| A3 | Ten scene transitions (DSP unload and reload) | Audio returns every time, no fatal error |
| A4 | Pause and resume the app; screen off and on | Audio resumes |
| A5 | Bluetooth or headphone route change mid-game | Continues on the new route |
| A6 | Latency | Menu cursor sound arrives within 100 ms of the input (measure with a high-speed recording) |

## 5. Touch and controls

| ID | Step | Pass |
|---|---|---|
| C1 | Touch on the second display maps to 3DS bottom-screen coordinates 320×240, corners included | Taps at the four corners and the centre land correctly (Zakuroishi clamps at `bridge.rs:167-182`) |
| C2 | Touch on the main display in single-screen layouts | Maps to the bottom-screen rectangle only |
| C3 | Physical buttons: A, B, X, Y, L, R, ZL, ZR, Start, Select, D-pad, both sticks | Each 3DS input works in menus and the field |
| C4 | Circle Pad diagonal and analog magnitude | Walking speed varies with the stick |
| C5 | Remapping persists across restarts | |

## 6. Display

| ID | Step | Pass |
|---|---|---|
| D1 | Dual display on Thor: top on main, bottom on second | |
| D2 | Single-display fallback (second display unavailable) | A stacked or large-top layout is used automatically |
| D3 | Internal resolution at 1×, 2× and 3× | No corruption; frame pacing stays at 30 fps |
| D4 | Widescreen override, if ported | Correct aspect ratio, matching smt4-recomp `docs/WIDESCREEN.md` |

## 7. Stability and performance

| ID | Step | Pass |
|---|---|---|
| X1 | 2-hour soak: field exploration, battles, menus | No crash; RSS does not grow monotonically |
| X2 | Handle count over the soak (`APT:U` question, `smt4-recomp/docs/PROGRESS.md`) | Kernel handle count stays bounded |
| X3 | Thermal: 30 min at 2× on Thor, fan on default | No throttling below 30 fps |
| X4 | Background, wait 10 min, foreground | Resumes or relaunches cleanly |
| X5 | Low-memory kill while paused | No save corruption |
| X6 | 50 save, load and transition cycles (scripted where possible) | No fatal error |

## 8. Regression record

For each release candidate, record a table of test ID, result (pass, fail or not run), and evidence path. "Not run" is never written as pass.
