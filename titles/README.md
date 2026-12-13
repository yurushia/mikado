# Titles

One folder per game Mikado plays, named by its 16-digit title ID:

```
titles/<TITLE_ID>/
  title.toml       identity, the expected decrypted file, native library, features, options, default settings, art
  overrides/*.c    optional: hand-written C compiled into title.so (3dsrecomp overrides: replace a whole function)
  patches/*.patch  optional: edits to the generated C where an override can't reach (the middle of a function)
  NOTICE.md        optional: licences of anything the folder's code was ported from
```

`python -I android/scripts/gen-titles.py` turns them into:

- `crates/titles/src/registry.rs` (setup's identification, overrides, picker art)
- `android/app/src/main/java/io/github/zakuro/android/TitleRegistry.java` (picker, game page, first-setup defaults)

`android/scripts/build-windows.ps1` runs it with `--check` and stops if either file is out of date.

Everything else is shared and keyed by title ID: saves (`files/savedata/<id>`), imports, mods, cheats and
states (`files/imports/<uuid>/data/{mods,cheats,states}/<id>`), texture packs, and settings
(`games` preferences, `<id>.*`).

## How titles stay apart

One APK, one runtime and one frontend serve every title, as EmblemDS does for its Fire Emblem games (one app, a
title list, per-title data keyed by title ID, no build variant per game). What each title has of its own:

| Per title | Where |
|---|---|
| Identity, expected file, features, defaults, art | `titles/<id>/title.toml` |
| Hand-written C | `titles/<id>/overrides/*.c` (compiled into that title's title.so only) |
| Generated-code patches | `titles/<id>/patches/*.patch` (applied to that title's generated C only, anchored on the instruction's address and opcode, so they fail instead of patching other code) |
| COMP-menu options | `[[features.options]]` in `title.toml`: each choice is a built-in enhancement of that title (`crates/zakuro-core/src/enhancements.txt`; the generator checks the names). SMT IV's multipliers, Easy Recruit and alignment display are options |
| Readers of the game's memory | `crates/zakuro-android/src/overlays/` (SMT IV's alignment reader), chosen by program ID, so they never run for another title |
| Code fingerprint | `Titles.Entry.codeVersion`, a hash of the title's overrides and patches; setup records it, and the COMP menu says when an install was built without them |
| Native code | its own `title.so`, built on the device at its setup (`files/imports/<UUID>/code/title.so`) |
| Saves | `files/savedata/<id>/` |
| Mods, cheats, save states | `files/imports/<UUID>/data/{mods,cheats,states}/<id>/`; mod layers `files/mikado/mods/<id>/` |
| Texture packs, HD movies | the title's own import folder |
| Settings | preferences `games`, keys `<id>.*` (and `<id>.advanced.*`) |
| Game-list art | `files/mikado/{art,backdrop}/<id>/` |
| Built-in codes, GPU workarounds, DLC mapping | rows keyed by `<id>` in `crates/zakuro-core/src/enhancements.{txt,rs}` and `loader.rs` |

Shared on purpose: GPU drivers, Lossless.dll's shaders, the on-device compiler kit, and app-wide preferences
(performance monitor, last game played). There is no persistent shader or pipeline cache to collide (pipelines are
built with no cache file; shaders are translated in memory).

## Adding a title

The example is Shin Megami Tensei IV: Apocalypse (`000400000019A200`), added this way.

1. **Read the dump's header** (title ID at NCCH 0x118, product code at 0x150, NoCrypto at 0x18F bit 2), for example with
   `scripts/build-title-so.ps1`, which refuses a title not yet in the registry and says its ID.
2. **Add `titles/<TITLE_ID>/title.toml`**, copying an existing one: `id`, `name`, `short_name`, `note`, `region`,
   `product_code`, `[file]` (containers, `decrypted = true`, `native_library = "title.so"`), `[features]`,
   `[defaults]`, optional `[art]`. Add `overrides/` if the title has hand-written C.
3. **Run `python -I android/scripts/gen-titles.py`.** It checks the file (ID format, product code, the library contract,
   that every default is a real setting) and writes both registries.
4. **Optional, by title ID in the shared code:** built-in enhancements (`crates/zakuro-core/src/enhancements.txt`), GPU
   workaround rows (`TONED`, `SQUEEZED`, `HELD` in `enhancements.rs`), and a DLC ID mapping (`SHARED_DLC` in
   `crates/zakuro-core/src/loader.rs`).
5. **Check it on a PC first:** `3dsrecomp analyze` and `build` on the dump, a headless boot (`zakuro-core` example
   `boot`), and `scripts/build-title-so.ps1` for the arm64 library.
6. **Rebuild the APK** (`android/scripts/build-windows.ps1 -Flavor mikado`). Setup, the game list, the game page and
   About list the new title with no other code change.
