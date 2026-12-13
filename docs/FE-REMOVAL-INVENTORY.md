# Fire Emblem removal inventory (fork `android/`, branch `smt4`)

Inspected 2026-12-13 on top of EmblemDS `d823c69` plus the earlier SMT4 flavor changes. The fork's files were
grepped case-sensitively for the Fire Emblem titles, features, title IDs and cart codes, and for the EmblemDS/ExaltDS
names. Every hit was then read and classified as one of:

- **REMOVE**: exists only for Awakening, Echoes or Fates, or is EmblemDS branding or release identity.
- **GENERALIZE**: generic machinery driven by Fire Emblem data. The data moves out, the mechanism stays and is fed
  by the per-title configuration.
- **RENAME**: shared code or UI carrying the EmblemDS/ExaltDS name.
- **KEEP**: shared runtime that SMT IV needs. A Fire Emblem mention there is only a comment recording where a
  generic emulation bug was found.

New project name: **Mikado**. App ID `io.github.mikadoport`, build flavor `mikado`, APK `mikado-*.apk`. It is
unofficial and not affiliated with Atlus, SEGA or Nintendo.

## 1. Rust

| Path | What it is | Verdict |
|---|---|---|
| `crates/exalt-mods/` (whole crate) | Awakening mods: `overrides/{recall_fate,feet,bonus_box}.c`, `overrides/tests/feet_test.c`, `src/feet/*` (feet models), `src/naga/*` (Naga's Tear layer), `src/awakening_eur.txt` (EUR address table), `art/clock*` (Naga's Tear icon), `examples/*`, `NOTICE.md` (fe-awakening-recomp licence), FE title-ID constants | **REMOVE**. The generic `src/lz.rs` (LZ11 decompression, used by backdrop) moves to the new `crates/titles` crate |
| `crates/zakuro-android/src/recall.rs` | Recall Fate runtime (Awakening globals, `zakuro_recall_*` exports) | **REMOVE** |
| `crates/zakuro-android/src/pages.rs` | Recall Fate's checkpoint memory, no other user | **REMOVE** |
| `crates/zakuro-android/src/logo.rs` | Extracts the "Fire Emblem Awakening" wordmark | **REMOVE** |
| `crates/zakuro-android/src/bridge.rs` | `Command::Recall`, `Game.nativeRecallTurns` JNI | **REMOVE** those parts |
| `crates/zakuro-android/src/platform.rs` | `Launch.recall_fate` read from `Game.recallFate()` | **REMOVE** field and call |
| `crates/zakuro-android/src/runtime.rs` | Recall wiring; `zakuro_bonus_box` export and `BONUS_BOX` | **REMOVE** those parts |
| `crates/zakuro-android/src/settings.rs` | `bonus_box` setting | **REMOVE** |
| `crates/zakuro-android/src/setup.rs` | On-device setup: feet and Naga's Tear stages, `exalt_mods::overrides` | **GENERALIZE**: no layer stages; overrides come from the title registry; JNI renamed to `TitleSetup` |
| `crates/zakuro-android/src/setup_game.rs` | Title identification | **GENERALIZE**: looks titles up in the registry (ID + product code) |
| `crates/zakuro-android/src/backdrop.rs` | Generic CTPK/BCH texture extraction plus a Fire Emblem `art()` table | **GENERALIZE**: art sources come from the registry (SMT IV: none yet) |
| `crates/zakuro-android/src/hd_import.rs`, `hd_locate.rs`, `movie_codec.rs`, `zakuro-gpu/src/movie*.rs` | HD movie replacement for any `.moflex` | **KEEP** (generic; SMT IV has 26 `.moflex`). JNI renamed `ExaltMovies` to `HdMovies`; FFmpeg shim `libexalt_ffmpeg.so` renamed `libport_ffmpeg.so` |
| `crates/zakuro-android/src/cart_art.rs`, `archive.rs` | Cart art from the game's own SMDH banner and icon; 7z mod import | **KEEP**. Comments renamed. `archive.rs` keeps an ignored local test naming an Awakening 7z path: removed |
| `crates/zakuro-Cargo.toml` | `exalt-mods` dependency; `lz4` (Recall Fate only) | **RENAME** to `titles`; `lz4` removed if no other user |
| `crates/zakuro-core/src/enhancements.txt` | Built-in enhancement codes. Fire Emblem blocks: `0A0500`, `9F100`, `1B4000`, `179800` | **REMOVE** the four blocks. Other games' blocks are upstream Zakuro data and stay; SMT IV's 60 FPS stays (not offered in the UI) |
| `crates/zakuro-core/src/enhancements.rs` | `TONED` (No glow), `SQUEEZED`, `HELD`: per-title GPU workaround tables, all Fire Emblem rows | **GENERALIZE**: tables emptied, mechanisms kept |
| `crates/zakuro-core/src/loader.rs` | `SHARED_DLC` (Fates SE's DLC under Birthright's ID) | **GENERALIZE**: table emptied, lookup kept |
| `crates/zakuro-gpu/**`, `zakuro-core/**` (other hits) | Comments naming the Fire Emblem scene where a generic GPU or kernel bug was found (held buffers, scissor, transfer padding, y2r) | **KEEP**: shared runtime, behaviour is not title-gated |

## 2. Java (`android/app/src/main/java/io/github/zakuro/android/`)

| File | Fire Emblem content | Verdict |
|---|---|---|
| `EmblemGames.java` | The three-game list, `awakeningMods`, `noGlow`, `combat`, `isAwakening` | **REPLACE** by `Titles.java` (generic Entry API) plus generated `TitleRegistry.java` |
| `Exalt.java` | App glue: package check, palette ("Chrom's navy and the Exalt's gold"), feet/Naga layer helpers, combat, first-setup defaults (No glow, combat) | **RENAME** to `Port.java`; palette replaced; feet/Naga/combat/No glow removed; first setup applies the registry's defaults |
| `ExaltHome.java` | Game page: Naga's Tear option, Awakening options step, EmblemDS text, save-export name | **RENAME** to `TitleHome.java`; Fire Emblem options removed; text rewritten |
| `ExaltSetup.java` | Setup: feet and Naga's Tear stages and arguments | **RENAME** to `TitleSetup.java`; layer stages removed |
| `ExaltMovies.java` | HD movie import (generic) | **RENAME** to `HdMovies.java` |
| `ExaltTelemetry.java` | Opt-in diagnostics to a server named only by a git-ignored `telemetry_url` resource (absent: unavailable) | **RENAME** to `Telemetry.java`, text rewritten; stays inert without a URL |
| `ExaltUpdater.java` | GitHub release updater (repo from a resource; empty: off), APK names `ExaltDS`/`EmblemDS` | **RENAME** to `Updater.java`; APK name `Mikado`; repo stays empty |
| `Sidebar.java` | In-game menu: Recall Fate, feet, Naga's Tear, Bonus Box, Combat rows, Awakening logo, EmblemDS strings, "Somniel's skin" | **REMOVE** the Fire Emblem rows; menu renamed (SMT-themed labels); palette replaced |
| `Game.java` | `recallTurns`/`recallFate`/`nativeRecallTurns`, "Quit EmblemDS?", ExaltDS comments | **REMOVE** the Recall parts; text rewritten |
| `GamePicker.java` | Launcher picker (generic loop over the title list), EmblemDS name and hints | **GENERALIZE** text; it lists whatever the registry holds |
| `Showcase.java`, `CartStage.java`, `CartArt.java`, `Glass.java`, `PerfOverlay.java`, `LogExporter.java`, `DebugSettings.java`, `Backdrop.java` | Generic picker visuals and tools with EmblemDS names, "Fire Emblem" line-split in `CartArt`, "60 fps combat" fact, Chrom's-navy ground, `exaltds_logs` folder | **RENAME** text and palette; `CartArt` line split made generic; facts generic |
| `Logo.java` | `load()` + `nativeExtract` (Awakening wordmark); `decode()` (generic) | **REMOVE** `load`/native; keep `decode` |
| `GameSettings.java` | `bonus_box` flag; ExaltDS in descriptions | **REMOVE** the flag; text rewritten |
| `SaveArchive.java` | Awakening `PMOC` Global-save header rule in loose save restore | **REMOVE** that rule (generic slot and size checks stay) |

Internal storage names `SharedPreferences "exalt"` and `files/exalt/mods/<id>` are renamed `mikado` (new package, so no data to migrate).

## 3. Tests (`android/app/tests/`)

`SetupIdentityCheck`, `SetupJobCheck`, `ModLayoutCheck`, `ZipSourceCheck`, `SaveLockProbeCheck`, `SaveArchiveCheck` and
`UpdaterCheck` use Fire Emblem IDs, names or packages as fixtures. Each is updated to the registry and the new names,
keeping what it checks. `ModLayoutCheck`'s region checks need a US and an EUR release: the registry's `KNOWN` region
table keeps the cart codes of a few other releases for lookups only.

## 4. Build, branding, assets, docs

| Path | Verdict |
|---|---|
| `android/exalt/AndroidManifest.xml`, `res/**` (EmblemDS shield/ember icon, navy theme, `exalt_repo`), `signing/lineage.bin` (EmblemDS signing lineage) | **REMOVE**: EmblemDS identity |
| `android/smt4/` (previous step) | **RENAME** to `android/mikado/`, with a new original icon and the dark theme |
| `android/exalt/clang-kit.py`, `cart3ds.py`, `assets/cart/*` (generic 3DS cartridge model, CC BY 4.0), `assets/licenses/3DS-CARTRIDGE-MODEL.txt`, `THIRD_PARTY_NOTICES.md` | **MOVE** to `android/kit/` (shared, not branding); notices rewritten for Mikado |
| `android/scripts/build-windows.ps1` | `exalt` flavor, `exaltds-release.p12` and lineage signing, telemetry `local-res`, `libexalt_ffmpeg.so` | **REMOVE** the exalt flavor and EmblemDS release signing; flavor `mikado`; generator check step added |
| `android/scripts/build-ffmpeg.sh` | FFmpeg build for HD movies | **KEEP**; shim renamed |
| `branding/emblemds-*`, `docs/screenshots/{emblemds-*,exaltds-*,hd-*}` | **REMOVE** |
| `.github/workflows/{discord-releases,correct-discord-release-note}.yml` | **REMOVE** (EmblemDS release announcements) |
| `README.md` (EmblemDS) | **REWRITE** for Mikado |
| `COMPATIBILITY.md`, `docs/*.md` from Zakuroishi (`android.md`, `native-library.md`, `testing.md`, …), `docs/zakuroishi.md` | **KEEP**: upstream reference docs; Fire Emblem mentions there are historical test records |
| `android/third_party/**` (libadrenotools, lsfg) | **KEEP**; their hits are false positives ("held" etc.) |

## 5. Applied (2026-12-13, uncommitted on `smt4`)

Fork diff against EmblemDS `d823c69`: 136 files, +1,674 / −9,471 lines.

### Renamed

| From | To |
|---|---|
| `EmblemGames.java` | `Titles.java` (generic entries; list from generated `TitleRegistry.java`) |
| `Exalt.java` | `Port.java` |
| `ExaltHome.java` / `ExaltSetup.java` | `TitleHome.java` / `TitleSetup.java` (JNI `Java_..._TitleSetup_*`) |
| `ExaltMovies.java` | `HdMovies.java` (JNI `Java_..._HdMovies_*`) |
| `ExaltTelemetry.java` / `ExaltUpdater.java` | `Telemetry.java` / `Updater.java` |
| `crates/exalt-mods/` | `crates/titles/` (only `src/lz.rs` and `NOTICE.md` kept, plus the new registry) |
| `android/exalt/{clang-kit.py, cart3ds.py, assets/}` | `android/kit/` |
| `android/smt4/` (previous step) | `android/mikado/` |
| On-device files | `libexalt-clang.so` → `libmikado-clang.so`, `libexalt-ld-.so` → `libmikado-ld-.so`, `libexalt_ffmpeg.so` → `libmikado_ffmpeg.so`, prefs `exalt` → `mikado`, `files/exalt/mods` → `files/mikado/mods`, `files/emblem/{art,backdrop}` → `files/mikado/...`, `.exalt-layers` → `.mikado-layers`, `Download/exaltds_logs` → `Download/mikado_logs`, intent extras `emblem_*` → `title_*`, resource `exalt_repo` → `mikado_repo` |

### Deleted

- **Features:** Recall Fate (`recall.rs`, `pages.rs`, `Command::Recall`, `Game.nativeRecallTurns`/`recallFate`, `Sidebar.recallFate`); the feet mod and Naga's Tear (`exalt-mods/src/{feet,naga}`, setup stages, sidebar and home options, layer helpers); Bonus Box (`bonus_box.c`, `zakuro_bonus_box`, the `bonus_box` setting); No glow and combat speeds (Fire Emblem rows of `TONED`/`SQUEEZED`/`HELD`, the `noGlow` and `combat` fields); the Awakening wordmark (`logo.rs`, `Logo.load`); the Awakening "PMOC" save rule; the Fates `SHARED_DLC` row; the ExaltDS settings migration; `lz4_flex`.
- **Data:** the four Fire Emblem blocks of `enhancements.txt` (688 lines); the EUR address table; the Fire Emblem `art()` table in `backdrop.rs`.
- **Assets:** `branding/emblemds-{banner.svg,icon.svg,icon.png}`; `docs/screenshots/{emblemds-banner.png, emblemds-picker.gif, exaltds-no-glow.jpg, exaltds-recall-fate.jpg, exaltds-recall-fate-intro.jpg, hd-awakening.jpg, hd-echoes.jpg, hd-fates.jpg}`; EmblemDS's launcher drawables; `crates/exalt-mods/art/clock-*`.
- **Release identity:** `android/exalt/AndroidManifest.xml`, `res/`, `signing/lineage.bin`; the `exalt` build flavor, its `-ReleaseVersion` mode and `exaltds-release.p12` signing; `.github/workflows/{discord-releases,correct-discord-release-note}.yml`.
- **Tests:** 9 Fire Emblem enhancement tests, the Fates DLC test, the Awakening 7z archive test, the Recall Fate decode assertion, and the 2 PMOC assertions. Fixtures that used Fire Emblem IDs now use SMT IV's or a fictional `0004000000FEED00`.

### Menu and dialog strings

| Where | Before | After |
|---|---|---|
| In-game menu header | EmblemDS v… | **COMP**  Mikado v… |
| Section labels | (one "Takes effect after Apply and restart") | **Terminal · saves**, **Burroughs · monitor**, **Apps · after Apply and restart**, **Cathedral · mods, drivers, settings**, **Leave the domain** |
| Rows | Quick Save / Quick Load / Save to slot / Load from slot | Quick save / Quick load / Save to a slot / Load from a slot |
| Rows | Export saves / Import saves | Export in-game saves / Import in-game saves |
| Rows | Device HUD | Device HUD (time, battery, network) |
| Rows | Combat: 30 fps (original) ▾ | Frame rate: The game's own ▾ (only for titles with frame-rate choices; SMT IV has none) |
| Rows | Mods / textures; "HD textures: import a pack in Mods / textures" | Mods & textures; "HD textures: import a pack in Mods & textures" |
| Rows | Restart game / Switch or add game / Quit EmblemDS | Restart the game / Back to the game list / Quit Mikado |
| Rows removed | Feet on the ground (feet mod); Naga's Tear (experimental); Unlock bonus box content; Recall Fate dialog | — |
| Game page | Step "Options: Fire Emblem Awakening only" + Naga's Tear dialog | removed |
| Game page | "…(the US release, Special Edition). EmblemDS builds… 5 to 15 minutes. Keep EmblemDS open…" | "…(US release, CTR-P-AMXE). Mikado builds… 5 to 25 minutes. Keep Mikado open…" |
| Game page | "…is set up. Press Play; the menu (Back in game)…" (+ Naga's Tear note) | "…is set up. Press Play; the COMP menu (Back in game) has the settings, mods and textures." |
| Save export file | EmblemDS-<code>-saves-<time>.zip | Mikado-<code>-saves-<time>.zip |
| Quit dialog, picker title and hints, updater, diagnostics, log export | EmblemDS / ExaltDS | Mikado |
| Showcase facts | 60 fps combat | Frame rate options |
| App label, theme | EmblemDS, Theme.ExaltDS (navy and gold) | Mikado, Theme.Mikado (black and dark grey, accent #7CCBEB) |

### Fire Emblem references kept, and why

| Where | Why |
|---|---|
| `crates/titles/src/lz.rs` header, `crates/titles/NOTICE.md`, `android/kit/THIRD_PARTY_NOTICES.md` | MIT attribution of `lz.rs` to the Fire Emblem: Awakening recompilation project: required by its licence |
| README, notices, manifest comment, `cart3ds.py` / `3DS-CARTRIDGE-MODEL.txt` | Credit to EmblemDS (MIT), which Mikado is built from and which painted the cartridge model's label |
| `zakuro-gpu/**`, `zakuro-core/src/{services,kernel,memory,lib.rs}`, `zakuro-android/src/platform.rs` | Comments in the shared runtime naming the scene where a generic emulation bug was found; the code is not title-gated |
| `enhancements.rs`, `loader.rs` comments; `Game.java` command 8 | Note that the Fire Emblem rows and Recall Fate were removed (so the empty tables and the gap in the numbering are explained) |
| `SetupIdentityCheck`, `setup_game.rs` tests, `UpdaterCheck`, `enhancements.rs` test | Assert that Fire Emblem titles and EmblemDS-named APKs are refused |
| `COMPATIBILITY.md`, `docs/*.md` (Zakuroishi's), `docs/index.html` | Upstream reference documentation and test records |
| `Sidebar.java`, `Telemetry.java` "Somniel" | Design credit and the telemetry server's protocol name (`X-Somniel-Key`); telemetry is off without a git-ignored URL |
