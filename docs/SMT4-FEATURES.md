# SMT IV optional features: multipliers, Easy Recruit, alignment display

Ported 2026-12-13 from [smt4-recomp](https://github.com/Invictus-potens/smt4-recomp) (MIT, commit `88bb446`) into Mikado,
for **Shin Megami Tensei IV (USA) only**. Uncommitted in the fork (`android/`, branch `smt4`). **Built and tested on a PC.
The author has tested the app on an AYN Thor Pro, but these options have not been signed off there one by one.** smt4-recomp played these 15+ hours on its own desktop build, which is the evidence for how they
behave in the game; this port changes how they are built in and switched on, not what they do to the game.

## 1. What you get

In the COMP menu (Back in game), **Apps** section, for SMT IV only. All off by default; each applies after **Apply and
restart**.

| Menu row | Choices | What it does |
|---|---|---|
| Macca multiplier | Off, x2, x3, x5 | Multiplies the Macca you **gain** (battle rewards, selling, quest rewards). Spending is not changed. |
| Hero EXP multiplier | Off, x2, x3, x5 | Multiplies the hero's battle EXP. |
| Demon EXP multiplier | Off, x2, x3, x5 | Multiplies battle EXP for demons, party and stock. |
| App Points multiplier | Off, x2, x3, x5 | Multiplies the App Points you gain. |
| Easy demon recruiting | switch | Every negotiation goes your way: answers please the demon, refusing or not having what it asks still works, and it doesn't run off with a gift or cut the talk short. It still asks for things. |
| Show Law/Chaos alignment | switch | "Alignment: Law (+12)" in the bottom-right of the top screen. +9 and up is Law, -9 and down is Chaos, Neutral between, as the endings count it. |
| Alignment change notices | switch | "Alignment +5 toward Law: Neutral (+8)" at the top for 4 seconds each time a choice changes it. |

Each multiplier is a menu so only one per resource can be on. The same settings are also in All settings → Game
enhancements (Macca x2 and so on), where nothing stops you turning two on for one resource; the later one wins.

**Not for Apocalypse.** Its code is a different build (17,979 functions against SMT IV's 11,838), so none of SMT IV's
addresses apply, and its menu shows none of these rows. Porting them would mean finding each hook again in its code.

**Shop and battle-result screens show the gain the game computed, not the multiplied one** (smt4-recomp's finding). The
saved total is multiplied: reopen the shop or status screen to see it.

## 2. How they work

| Feature | How it reaches the game | Where it lives |
|---|---|---|
| Macca, App Points | Hand-written C replaces `addMacca` (0x00295EAC, and the NOP entry 0x00295EA8) and `addAppPoints` (0x0026E8A0); it multiplies the gain, then runs the game's own function | `titles/00040000000E5C00/overrides/multipliers.c` |
| Hero EXP, Demon EXP | The gain is added in the middle of the battle-results function, where no override can stand. A patch edits the generated C at that instruction, anchored on its address and opcode, to call `smt4_boost_exp` and `smt4_boost_demon_exp` | `patches/smt4.patch`, `overrides/multipliers.c` |
| Easy Recruit | Negotiation is a script that asks "debug settings" the shipped game never sets. A patch at 0x002F1298 passes that read through `smt4_talk_debug`, which answers with the settings that make each check go your way | `patches/smt4.patch`, `overrides/recruit.c` |
| Alignment | Read from the game's memory each frame by the app (the signed halfword at `[0x0043E2A8 + 4] + 0x104`) and drawn by `Game.updateTitleOverlay`. No game code is changed | `crates/zakuro-android/src/overlays/smt4_alignment.rs` |

**Control bytes.** A built-in enhancement ("Macca x2" and so on, in `crates/zakuro-core/src/enhancements.txt`) writes a
byte into the slack after the game's `.bss` (0x004EFE34 to 0x004F0000: mapped, zeroed, never used by the game) every
frame; the override reads it, uses it as the multiplier, and clears it, keeping the value for 100 ms so several gains in
one frame all get it. Turning the option off stops the writes, so the byte reads 0 and the multiplier is x1. A save
state saved while an option was on still carries its byte, which is why the override clears it itself.

| Byte | Meaning |
|---|---|
| 0x004EFF00 | Macca multiplier |
| 0x004EFF01 | Hero EXP |
| 0x004EFF02 | App Points |
| 0x004EFF03 | Demon EXP |
| 0x004EFF05 | Easy Recruit |
| 0x004EFF06, 0x004EFF07 | Show Alignment, Alignment Notices (written for completeness; the app reads these settings directly) |

**Built into the game's code.** The overrides and patches are compiled into SMT IV's `title.so` by the same on-device
build (3dsrecomp, in `third_party/3dsrecomp`, gained a patch step; see its `PATCHES.md`). With every option off
they return what the game passed them and the game plays as before. The enhancements are for build `rev0` (the base
cart) only, the build the addresses were found on.

**An install that predates this needs one rebuild.** The multipliers and Easy Recruit exist only in code built with
this version. Setup records a fingerprint of the title's overrides and patches; if an installed game doesn't have the
current one, the COMP menu says so above the options: choose **Set up the game again** once. The alignment display
needs no rebuild.

## 3. Verified

| Check | Result |
|---|---|
| Override C against a stand-in environment (`titles/00040000000E5C00/tests/overrides_test.c`, built with gcc) | 25 checks pass: everything off returns what the game passed; each multiplier x2/x3/x5; spending and gains of 0 untouched; saturation at the largest positive value; the 100 ms window; the NOP entry; demon EXP written back so the later undo sees the same value; each Easy Recruit setting and expiry |
| Patches against the real generated code of the user's dump | **3 of 3 applied** (anchors and expected text found, once each) |
| SMT IV built on the PC with overrides and patches (3dsrecomp, gcc) | OK, 145 files, 3 overrides, library 261 s; boots to the same menus with 0.06% interpreted, in every run |
| Enhancement to game memory | In the fork's harness, each option logs "enhancement … on" and writes its byte: Macca x5 gives `05` at 0x004EFF00; all on gives `05 03 05 02 00 01 01 01`; off leaves every byte 0 |
| SMT IV's arm64 `title.so` with overrides and patches, NDK clang (`scripts/build-title-so.ps1`) | OK, 114,595 entries (as before), 3 overrides, 3 of 3 patches, host contract passes. One new import, `clock_gettime`, a C-library function the device has |
| Alignment reader against a fake game memory | 8 tests: sides at ±9, notices only for a change of up to 30, no notice for a save loaded, nothing before the game has made its state, never created for another title |
| Options and settings in Java | 32 checks: SMT IV has 7 options, Apocalypse none, one choice per resource, independence, fingerprint |
| 3dsrecomp patch step | 76 unit tests pass (5 new) |
| Rust, Java, APK | `titles` 8, `zakuro-core` enhancements/loader 12, `zakuro-android` 84; other Java checks unchanged; APK builds |

## 4. Not verified

- **Everything in play.** None of it has run on a device. The headless boots reach the menus; none gets to a battle, a
  shop or a negotiation, so a multiplier has never been seen applying to a real gain in this port. smt4-recomp's
  15+ hours cover that for its build of the same code; the difference here is that the overrides are built for
  interface version 8 (`TAIL_CALL`), by NDK clang on the device.
- **The alignment overlay's look and position** on the Thor, and that the notice fits and disappears.
- **A save state** loaded after the option was changed.
- **Apocalypse**: unsupported by design.
- **A game update** (1.2.0): addresses were found on the base cart (`rev0`). Setup builds from the base cart only.

## 5. Device test procedure (SMT IV)

0. **Rebuild first.** Install the APK. Open SMT IV's COMP menu: the note about the install predating these options
   should show above the rows. Choose Back to the game list, open SMT IV, **Set up the game again**, and wait for it.
   The note must then be gone. (The setup log should say `3 of 3 patches to the generated code applied`.)
1. **Everything off.** Play: battle, a shop sale, a negotiation. Nothing should differ from before.
2. **Macca.** Set Macca multiplier x5, Apply and restart. Note Macca, sell one item (or win a battle that pays Macca):
   the total should rise by five times the amount the shop or result screen shows. Spending (buying) must cost the
   normal price. Set Off, restart, sell again: back to the shown amount.
3. **Hero EXP and Demon EXP.** x5 for each in turn. A battle should give the hero five times the EXP the result screen
   shows, and the demons (party, then stock) five times theirs; check that the level-ups are consistent with it. Test
   a battle where the game "undoes" an EXP add if you know of one.
4. **App Points.** x5, then complete something that pays App Points.
5. **Easy Recruit.** Negotiate with a demon that normally refuses: every answer should please it, refusing or lacking
   what it asks should still work, and it should not run off or take a gift and leave.
6. **Alignment.** Turn on Show Alignment and Alignment Notices. The corner should read Neutral (0) at the start, and a
   story choice should show a notice and move the number. A save loaded should change the number without a notice.
   The text must be readable on the top screen and not cover the performance monitor (top-left).
7. **Mixing.** Several options on at once, in a long battle with many gains, then a save state saved with one on, loaded
   after turning it off: the multiplier should be gone.
8. **Apocalypse.** Its COMP menu must show none of these rows, and its alignment must never appear.
9. **Stability.** An hour of play with all options on: no crash, no change in the performance monitor.

If a multiplier does nothing after step 0, copy the diagnostic log (COMP → Cathedral → Save diagnostic log); the setup
section of it names each patch it applied.

## 6. Files

In the fork (`android/`):

| File | Change |
|---|---|
| `titles/00040000000E5C00/overrides/multipliers.c`, `recruit.c` | the ported overrides (new) |
| `titles/00040000000E5C00/patches/smt4.patch` | the three generated-code patches (new) |
| `titles/00040000000E5C00/tests/overrides_test.c`, `tests/stub/overrides.h` | C unit tests (new) |
| `titles/00040000000E5C00/NOTICE.md` | smt4-recomp's licence and what was ported (new) |
| `titles/00040000000E5C00/title.toml` | the seven `[[features.options]]` |
| `third_party/3dsrecomp/src/patches.rs` (new), `build.rs`, `main.rs`, `PATCHES.md` | the generated-code patch step |
| `crates/titles/src/lib.rs`, `registry.rs` (generated) | `Title::patches`, `patches()` |
| `android/scripts/gen-titles.py` | patches, options (checked against the enhancement list), code fingerprint, Unicode-safe Java |
| `crates/zakuro-core/src/enhancements.txt`, `enhancements.rs` | the 15 SMT IV rows, the credit line, a test |
| `crates/zakuro-android/src/setup.rs` | writes the title's patches and passes them to the build |
| `crates/zakuro-android/src/overlays/mod.rs`, `smt4_alignment.rs` (new), `lib.rs`, `runtime.rs`, `platform.rs` | the alignment reader and its JNI call |
| `tools/build-title/` | builds a title with its registry overrides and patches |
| `android/app/.../Titles.java`, `Port.java`, `Sidebar.java`, `Game.java`, `TitleSetup.java`, `TitleRegistry.java` (generated) | options, menu rows, the overlay views, the code fingerprint |
| `android/app/tests/TitleOptionsCheck.java` (new), `ModLayoutCheck.java` | tests |
| `android/kit/THIRD_PARTY_NOTICES.md`, `titles/README.md`, `README.md` | credits and docs |

Also: `docs/SMT4-FEATURES.md` (this file) and `scripts/build-title-so.ps1`.
