# Title integration scaffold: where SMT4-specific work goes

> **Update 2026-12-13:** implemented in the fork as a title registry: `titles/<TITLE_ID>/title.toml` (+
> `overrides/*.c`) → `android/scripts/gen-titles.py` → Rust `crates/titles` and Java `TitleRegistry`/`Titles`.
> See `titles/README.md` and `docs/FE-REMOVAL-INVENTORY.md` §5. The EmblemDS file table in §3 below is
> historical; the Fire Emblem code it lists has been removed.

This project keeps **upstream code unmodified** in `upstream/` and puts **its own work** in `titles/`, `android/`, `scripts/` and `docs/`. When the Android app is forked from EmblemDS, the fork goes in `android/` as its own git history, starting from a recorded EmblemDS commit. Our changes are then commits on top of it, so `git diff <pin>..HEAD` shows them.

## 1. Layout

```
titles/00040000000E5C00/          # everything specific to SMT4 USA (this project's own files)
├── title.toml                    # identity + expectations (this project's own format, see §2)
├── overrides/                    # hand-written C replacing generated functions (3dsrecomp overrides)
│   └── README.md                 # what goes here, provenance rules
├── patches/                      # anchored text patches to generated C (smt4-recomp patch.rs style)
│   └── README.md
├── settings/
│   └── defaults.toml             # per-title default settings to seed GameSettings (proposed values)
└── cheats/
    └── README.md                 # where the title's built-in enhancements and cheats come from
```

None of these files contain game data. They hold metadata, documentation, and later hand-written C written at guest addresses, which smt4-recomp also publishes under MIT.

## 2. `title.toml`

`title.toml` is **this project's own manifest**. Nothing upstream reads it. It records what the build scripts and the app must check, so those values live in one place and aren't scattered as constants. When the Android fork exists, the values are copied into the upstream mechanisms in §3, and a test checks they match.

## 3. Where each item goes in the EmblemDS-based app

From EmblemDS `d823c69` (see [`ANALYSIS.md`](ANALYSIS.md) §5):

| # | Item | EmblemDS location (to edit in our fork) | Source of truth here |
|---|---|---|---|
| 1 | Title ID constant | `crates/exalt-mods/src/lib.rs:11-20` (rename the crate to an SMT4 one) | `title.toml` `[identity]` |
| 2 | Title identification and refusal text | `crates/zakuro-android/src/setup_game.rs:6-50` (`Game` enum, `identify()`, error at `:42`) | `title.toml` `[identity]`, `[dump]` |
| 3 | UI entry (name, cart code, feature flags) | `android/.../EmblemGames.java:63-74` (`Entry`, `ALL`) | `title.toml` `[ui]` |
| 4 | Built-in enhancements (60/30 FPS, widescreen) | `crates/zakuro-core/src/enhancements.txt`. **SMT4 already has `= 00040000000E5C00` with 60 FPS at `:34-36`.** | `cheats/README.md` |
| 5 | Build-time C overrides | `exalt_mods::overrides(program_id)` returns `(name, text)`, written to `work/overrides` (`setup.rs:153-192`) | `overrides/*.c` |
| 6 | Text patches to generated C | **Not supported by EmblemDS.** It needs a hook between the `Generated` event and compile in `recomp3ds::build`. **Needs confirmation** that 3dsrecomp `730fbac` exposes such a step; otherwise port each patch to an override. | `patches/` |
| 7 | Per-title default settings | `GameSettings` (SharedPreferences `"games"`, keys `<ID>.*`) and EmblemDS `Exalt.firstSetup` (`Exalt.java:610-620`) | `settings/defaults.toml` |
| 8 | GPU workarounds | `enhancements.rs` `TONED` / `SQUEEZED` / `HELD` (FE-specific, remove) | none yet |
| 9 | DLC sharing | `loader.rs:50` `SHARED_DLC` (FE Fates, remove) | none |
| 10 | Picker art | `backdrop.rs:303-324` (FE, remove or replace with SMDH icon via `smdh.rs`) | none |
| 11 | App ID, branding, signing | `android/exalt/AndroidManifest.xml`, `res/values/exalt.xml`, `build-windows.ps1:55-58, 201-209` | `README.md` |
| 12 | Tests | `android/app/tests/` (`SetupIdentityCheck.java`, `ModLayoutCheck.java`) | `docs/TEST-PLAN.md` |

**Fire Emblem code to remove in the fork:** `crates/exalt-mods/{overrides,src/feet,src/naga,src/awakening_eur.txt}`, `zakuro-android/src/recall.rs`, the FE blocks in `enhancements.txt`, `TONED`/`SQUEEZED`/`HELD` entries, `SHARED_DLC` Fates entry, `backdrop.rs` FE art, FE cart assets and branding, and the Discord release workflows.

## 4. The native library build step

There are two paths, both producing the same artifact contract: an arm64 `title.so` with ABI 4–8 and no `recomp_fastmem`, installed read-only at `files/imports/<UUID>/code/title.so`.

1. **On device (target product path).** The app's first-run setup runs `recomp3ds::build::build` with clang-kit and passes `titles/00040000000E5C00/overrides/` (compiled into the APK as `include_str!` data, the way `exalt-mods` does it).
2. **On a PC (development path, faster iteration).** Zakuroishi's `tools/build-title`: `zakuro-build-title <ROM> <NEW_OUT_DIR> <NDK>` (Zakuroishi `docs/native-library.md:93-96`). It has **no overrides argument**, so for overrides use `3dsrecomp build --overrides` with `CC` set to the NDK clang and the flags in [`ANALYSIS.md`](ANALYSIS.md) §7. **Needs confirmation** that `3dsrecomp build` accepts extra linker flags or a `CC` wrapper for the Android target. Check `src/compile.rs` and `src/build.rs` at `730fbac`.

`scripts/build-title-so.ps1` is a placeholder that documents these two paths and refuses to run until the confirmations above are resolved.

## 5. Rules for this folder

- No file here may contain bytes from the game: no code, no RomFS file, no generated C, no screenshots.
- Overrides are written at **guest addresses** for title `00040000000E5C00` and code version `rev0` (base cart). An update would change addresses. Override files must say which build they target.
- Anything taken from smt4-recomp (MIT) keeps its copyright notice and a `Source:` line with the upstream path and commit.
