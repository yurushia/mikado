# The Android app (`android/`)

> This is a running log of the conversion from EmblemDS. Early entries describe intermediate states (an `smt4` flavor,
> Fire Emblem features still present); later entries and [FE-REMOVAL-INVENTORY.md](FE-REMOVAL-INVENTORY.md) supersede them.

This repository started from [EmblemDS](https://github.com/teton-dev/EmblemDS) at tag `v1.1.2`
(`d823c692f08ca6935eba91142022e755325250a5`), which is itself built on Zakuroishi and Zakuro. The upstream commit history
is not carried over; the credits and licence notices ([LICENSE](../LICENSE), [THIRD_PARTY_NOTICES](../android/kit/THIRD_PARTY_NOTICES.md))
keep their authorship, and the pinned upstream revisions are in [UPSTREAM-PINS.md](UPSTREAM-PINS.md). Where this document
says "the fork" or "upstream", it means that EmblemDS snapshot.

Planned changes (docs/TITLE-INTEGRATION.md §3): remove the Fire Emblem features, add the SMT4
entries from `titles/00040000000E5C00/`, give it a new application ID, name and signing key
(kept in `local/`).

Licensing: EmblemDS, Zakuroishi, Zakuro and 3dsrecomp are MIT; keep their LICENSE and
THIRD_PARTY_NOTICES (regenerated to match the clang-kit pins).

## Status (2026-12-13)

- First APK built from `smt4` = EmblemDS `d823c69` plus **one change**: the libffi pin in `android/exalt/clang-kit.py`, because 3.8.2 is gone from the Termux pool (see TOOLCHAIN gotcha 4). Uncommitted.
- Output: `local/build/apk/exaltds-20261213-120939-802dc96d.apk`, 81.0 MB, SHA-256 `88a5ddc211d60b8cfac7185a2af4aea1f9fe75ef13a35a27a46ee6481a520b49`.
  - Package `io.github.exaltds` 1.1.2 (versionCode 11), minSdk 30, targetSdk 35, compileSdk 37, arm64-v8a only, launcher `GamePicker`.
  - Signed with the local test key `CN=Zakuro Android Windows Test`, certificate SHA-256 `74457f5a…af3d`. This is **not** EmblemDS's key, so it can't update an installed EmblemDS.
  - Contains `libzakuro_android.so` (9.9 MB), driver and frame-generation helpers, and the on-device compiler (`libexalt-clang.so`, `libexalt-ld-.so`, `libLLVM.so` 127 MB, `libclang-cpp.so` 60 MB, …). Assets: licences, `clang-kit.zip`, and the cartridge model. No game data.
- That build was still the Fire Emblem app.

### SMT4 flavor (2026-12-13, uncommitted on `smt4`)

Changes on top of `d823c69`. `git -C android diff` shows them all.

| File | Change |
|---|---|
| `android/exalt/clang-kit.py` | libffi 3.8.2 → 3.8.3 (Termux pool) |
| `crates/exalt-mods/src/lib.rs` | `SMT4_USA = 0x0004_0000_000E_5C00` |
| `crates/zakuro-android/src/setup_game.rs` | `Game::Smt4` only. Needs title ID **and** product code `CTR-P-AMXE`; refuses the Fire Emblem titles; `has_awakening_mods` is always false. 3 Rust unit tests. |
| `android/app/src/main/java/.../EmblemGames.java` | `SMT4` entry (no 16:9, no 60 fps, no HD movies, no No glow). `ALL = {SMT4}` is what setup and the picker take. `KNOWN` keeps the Fire Emblem entries for region lookups (`ModLayout.regionNames`). `setupEntry` refuses anything not in `ALL`. |
| `android/app/src/main/java/.../Exalt.java` | `Exalt.is()` also true for `io.github.smt4native`, so the app runs single-purpose |
| `android/app/tests/SetupIdentityCheck.java` | Rewritten for SMT4-only setup (13 checks) |
| `android/scripts/build-windows.ps1` | `-Flavor smt4`: package `io.github.smt4native`, APK `smt4native-*.apk`, manifest and res from `android/smt4`, shares exalt's clang-kit and cart assets (`$onDevice`). Telemetry and the EmblemDS release key stay exalt-only. |
| `android/smt4/` (new) | Manifest copied from `android/exalt` with package `io.github.smt4native`, label "SMT4 Native", versionCode 1 / 0.1.0-dev, saves authority `io.github.smt4native.saves`. `res/` copied from exalt with `exalt_repo` set empty (no update checks). |

Results:

- Rust `setup_game` tests: 3/3 pass.
- Java host checks: identical to unmodified upstream, except `SetupIdentityCheck` (13 checks, pass). `GameImportCheck:319`, `ImportPlanCheck:550` and `NativeLibraryCheck:72` fail **the same way on the unmodified upstream** on this PC.
- APK `local/build/apk/smt4native-20261213-122524-000dd984.apk`, 80.8 MB, SHA-256 `98453b10576588481d35fa3e5490b869158d6ceb8b65e3087e43b4d6cf45a127`. Package `io.github.smt4native` 0.1.0-dev, label "SMT4 Native", minSdk 30, targetSdk 35, arm64-v8a, launcher `GamePicker`, saves authority `io.github.smt4native.saves`, Vulkan 1.3 required. Signed with the local test key. No `title.so` or other game data inside.
- **Device status (later):** the author has since set both titles up and run them on an AYN Thor Pro. This section is the record of the first build, before that.

Still Fire Emblem: UI strings ("EmblemDS"), the icon, the cartridge art, `exalt-mods` overrides and layers, `recall.rs`, the Fire Emblem `enhancements.txt` blocks and `TONED`/`SQUEEZED`/`HELD`, `SHARED_DLC`, and `backdrop.rs`. These are unreachable for SMT4 but still shipped. Check before release: the INTERNET permission (only update checks and telemetry used it; both are off in this flavor).

### Mikado (2026-12-13, uncommitted on `smt4`)

The fork is now **Mikado**, a standalone SMT IV app: see `docs/FE-REMOVAL-INVENTORY.md` §5 for every rename, deletion and
string change.

- Package `io.github.mikadoport` 0.1 (versionCode 1; the app's About line reads "Mikado v0.1"), label "Mikado", flavor `mikado` (`android/mikado/`), saves
  authority `io.github.mikadoport.saves`, its own signing key `CN=Mikado (local build)`, certificate SHA-256
  `1c1dd5ea561dd00af3b31563bc8010cc87caef3ad928c0b4537a823b9cc2910b`. No EmblemDS key, lineage or release channel.
- Titles: `titles/<TITLE_ID>/title.toml` → `android/scripts/gen-titles.py` → `crates/titles/src/registry.rs` and
  `TitleRegistry.java`. The build runs `gen-titles.py --check`.
- APK `local/build/apk/mikado-20261213-131758-422b9b25.apk`, 80.6 MB, SHA-256
  `a80044190bc344541fa56b6c02dfb34a7fee8c40922a8e86ec02bcc0af5665a8`.
- Checks:
  - Rust: `titles` 6/6, `zakuro-core` enhancements+loader 11/11, `zakuro-android` 68/68 (5 ignored, real dumps).
  - Java host checks: 11 pass. `GameImportCheck:319`, `ImportPlanCheck:550` and `NativeLibraryCheck:72` fail as they
    do on unmodified upstream.
  - `check-no-game-data.ps1` OK.
- **Permissions (later):** `INTERNET`, `ACCESS_NETWORK_STATE` and `REQUEST_INSTALL_PACKAGES` were removed along with the
  update checker, the opt-in diagnostics upload and the HUD's network indicator; the manifest declares no permissions.

## Building (Windows)

```powershell
./android/scripts/build-windows.ps1 -Flavor mikado `
  -Ndk <repo>/local/build/toolchain/android-ndk-r27c `
  -CMake <repo>/local/build/toolchain/cmake-3.31.6-windows-x86_64/bin/cmake.exe `
  -JavaHome <JDK 17, 8.3 path; set $env:JAVA_TOOL_OPTIONS="-Dfile.encoding=UTF-8"> `
  -Sdk <Android SDK> -OutputDirectory <repo>/local/build/apk
```

The script calls the Rust toolchain as `1.95.0`; on Windows set `rustup set default-host
x86_64-pc-windows-gnu` first, or `1.95.0` resolves to the MSVC toolchain. Without a release key
it signs with a generated test key in `<OutputDirectory>/private-signing/` (git-ignored).
