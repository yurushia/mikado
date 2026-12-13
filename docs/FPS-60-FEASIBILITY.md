# 60 FPS for SMT IV (USA): feasibility

Analysis only, 2026-12-13. No code was changed. Evidence comes from:

- the reference repos and the Mikado fork;
- three headless runs of the user's dump on desktop Zakuro `14e5786` with the `730fbac` library. Same input and clock;
  outputs in `local/test-data/fps/`, git-ignored.

## Two different things

| | What it means | What happens to the game |
|---|---|---|
| **Render at 60** | 60 pictures a second are shown; the game still updates 30 times a second | Nothing: same speed, same timing, same saves |
| **Simulate at 60** | The game's own loop runs 60 times a second | Everything counted in frames runs twice as fast unless each such system is patched |

## 1. Where the 30 FPS cap is enforced

- **Not in the runtime.** Zakuro emulates the 3DS's 60 Hz vblank. Mikado's `frame_cap` setting
  (`GameSettings.java:65`) only limits presented pictures, and `speed_limit` (`:63`) is the emulated clock's speed.
  Neither caps the game at 30.
- **In the game's own loop.** It waits for vblanks between frames. The byte at **`0x004E3BA0`** controls how many:
  - shipped value 1, which waits two vblanks: 30 FPS;
  - the community "60 FPS" code (`crates/zakuro-core/src/enhancements.txt`, `= 00040000000E5C00`, `204E3BA0 00000000`)
    writes 0, which waits one vblank: 60 FPS.
- **Measured over 3,600 refreshes:**

  | | Shipped | 60 FPS code |
  |---|---|---|
  | `0x004E3BA0` | 1 | 0 |
  | Display transfers | 5,106 | 9,192 |
  | Fills | 6,808 | 12,256 |

  So the game finishes about twice as many frames per refresh.
- **Needs confirmation:** which function reads `0x004E3BA0`, and what the neighbouring word **`0x004E3B9C`** is. It is 1
  normally and became 664 with the code on, so it may be a pacing counter or delta. Check with a memory-read
  watchpoint on both addresses in Zakuro's interpreter (run with the library off so every access is observable), or
  with frame-by-frame dumps (`ZAKURO_DUMP_MEM` plus `ZAKURO_DUMP_MEM_AT`).

## 2. Is game logic tied to frame count?

**Yes, for what has been observed.**

- **smt4-recomp** (15+ hours played) says the logic is tied to the frame rate, so with the 60 FPS code "everything
  runs twice as fast" (`upstream/smt4-recomp/README.md`, Cheats table).
- **Zakuro's enhancement note** says the same: "The whole game runs twice as fast with it." Its README adds that most
  games with such codes "count time in frames".
- If the game used real elapsed time, halving the wait would not double its speed. So movement, menus and the systems
  players noticed advance a fixed step per frame.

| System | Expected at 60 simulated FPS | Basis |
|---|---|---|
| Field movement, camera, encounters | 2× speed | Observed whole-game speed-up |
| Battle animations, turn and effect timing | 2× speed | Same |
| Menus and UI tweens | 2× speed | Same |
| Event scripts (flowscript waits in frames) | 2× speed; text and voice may desync | Negotiation is a flowscript (`docs/RECRUIT.md`). **Needs confirmation** that its waits count frames |
| Music and stream playback (BCSTM) | Normal tempo (the DSP plays on its own sample clock) | Runtime design. **Needs confirmation** by listening |
| Sound effects and voices triggered by logic | Fire twice as often or early | Follows the logic |
| Mobiclip cutscenes (`.moflex`, 26) | **Needs confirmation**: decoded by game code; if paced per frame, video runs 2× against audio | Not measured |
| Play-time clock in the save | **Needs confirmation**: counts double if it counts frames | Not measured |

## 3. Fixed-step, delta-time or hard-coded per-frame values?

- **Fixed-step per frame** for what is observed, and no delta compensation that takes effect.
- Fire Emblem's engine has an explicit pacing struct: fewest and most vblanks a frame, this frame's delta, vblanks
  counted. EmblemDS used it (see §5). Whether SMT IV has an equivalent (`0x004E3B9C`?) and which systems read it is
  **unknown**. Finding out means reverse engineering the game's main loop.

## 4. Do the runtime or the recompiled code assume 30 FPS?

- **No.** 3dsrecomp translates the game's instructions as they are, and Zakuro runs vblanks at 60 Hz. The 30 FPS
  cadence is the game's own choice (§1). Both runtimes already ran the 60 FPS code.
- **Cost:** at 60 simulated FPS the CPU and GPU do about twice the work per second. In the headless desktop run, the
  60 FPS case took 126 s for 60 s of game time against 38 s shipped, and interpreted code rose from 0.06% to 0.85%.
  That harness isn't representative of the Thor's GPU, but doubling the work at 2–3× resolution is a real risk on the
  device.

## 5. What the reference projects do

| Project | Approach | Result |
|---|---|---|
| Zakuro, Zakuroishi, Mikado (fork) | Built-in "60 FPS" code for SMT IV (`enhancements.txt`) | Simulates at 60: whole game 2×. Mikado deliberately doesn't offer it (`titles/.../title.toml`: `frame_rates = []`) |
| smt4-recomp | "60 FPS" and "30 FPS" cheats with warnings | Same 2× speed. Turning 60 off does **not** restore 30; the "30 FPS" code writes the 1 back, and a save state keeps whichever is set (`docs/PROGRESS.md`) |
| EmblemDS (Fire Emblem Fates, Echoes, Awakening) | "Combat 60 fps (original speed)": request one vblank a frame, then a small assembly patch for **each** frame-counted battle system (wait, timers, swirl clock, trail zoom, blend) to step by the frame's delta (`upstream/EmblemDS/crates/zakuro-core/src/enhancements.txt` ~lines 400–490, `enhancements.rs` test notes) | True 60 at normal speed, but **battle scenes only**, one game build each, by reverse engineering every system |
| Zakuro and Mikado runtime | **Frame interpolation** (`interpolate`, `crates/zakuro-gpu/src/interpolation.rs`): matches each draw with the previous frame's and draws it again with shader inputs (mostly matrices) halfway between | Renders at 60, simulates at 30. Game untouched |
| Zakuroishi and Mikado | **Frame generation** (`frame_generation`, Lossless Scaling's shaders, the user's own `Lossless.dll`) | Image-based in-between pictures; more input delay and smearing on text |

## Assessment

**Safe at 60 today: presentation only.**

- Frame interpolation or frame generation gives 60 pictures a second with the game's logic, saves, scripts, audio and
  cutscenes untouched.
- Caveats:
  - **Not verified on SMT IV.** In the headless run (`ZAKURO_INTERPOLATE=1`) interpolation never switched on (no
    in-between count was reported), so it has to be tried in the app with the hardware renderer.
  - Upstream recommends a Turnip driver; the stock driver can slow games down.
  - It adds a little input delay.
  - Draws it can't match (cuts, effects, 2D UI) stay at 30.

**Not safe: simulating at 60** (the existing code, or simply removing the cap).

- The whole game runs twice as fast.
- Risks:
  - Scripted events and negotiations play out faster, and voices and text may desync.
  - Cutscenes may desync (**needs confirmation**).
  - The in-game play-time clock may count double into saves (**needs confirmation**).
  - Save states keep the setting, and turning the code off doesn't restore 30 without the explicit 30 FPS write.

**60 simulated FPS at normal speed is not practical as a general option.**

- It needs every frame-counted system converted to step by a delta: field movement and camera, encounters, battle
  animations and timers, UI tweens, the flowscript wait instruction, sound triggers, movie pacing, and the play-time
  counter.
- Each must be located in the game's code and patched (overrides or code patches), then tested across the whole game.
- EmblemDS managed this only for battle scenes of one build per game. For an RPG of SMT IV's size (exploration,
  battles, menus, scripts, cutscenes), and with `0x004E3B9C`'s role unknown, it is a large reverse-engineering project
  with a long tail of timing bugs.
- A narrow scope (for example the field camera and movement only) would also leave the game inconsistent: smooth in
  one place, 30 elsewhere, plus seams where the systems meet.

## Recommended approach

1. **Least invasive: a toggleable 60 FPS *display* mode using the existing frame interpolation.**
   - No game-logic changes.
   - Expose it for SMT IV as an Apps row ("Smooth motion (60 fps display)") driven by a registry feature, for example
     `features.smooth_motion = true` in `titles/00040000000E5C00/title.toml`. That means:
     - generator support for the new feature (`android/scripts/gen-titles.py`);
     - a `Titles.Entry` field;
     - a row in `Sidebar.buildMain()` that sets the existing `interpolate` setting (`GameSettings.java:69`). The
       runtime side already exists (`crates/zakuro-gpu/src/interpolation.rs`, `crates/zakuro-gpu/src/lib.rs`).
   - Before shipping it, verify on the Thor:
     - field, battle, menus and a cutscene with interpolation on;
     - stock driver against Turnip;
     - input delay and frame pacing (test plan D3 and X3).
2. **Keep the logic-60 code unavailable**, as now (`frame_rates = []`). If it is ever offered, offer it only as a
   paired choice like EmblemDS's combat speeds (60 FPS, and a 30 FPS write that restores `0x004E3BA0 = 1`), labelled
   as doubling game speed.
3. **Optional research, before any logic patch:** identify the readers of `0x004E3BA0` and `0x004E3B9C`, and whether
   SMT IV's engine already has a delta that some systems honour. Only if a pacing struct like Fire Emblem's exists, and
   most systems already use its delta, would a targeted timing patch become worth estimating.

## Files and functions involved

| Purpose | Location |
|---|---|
| Game's frame-interval byte | `0x004E3BA0` (byte, 1 = 30 FPS); neighbour `0x004E3B9C` (unknown) |
| Built-in 60 FPS code | `crates/zakuro-core/src/enhancements.txt`, `= 00040000000E5C00` block |
| Per-title frame-rate options (off) | `titles/00040000000E5C00/title.toml` `[features] frame_rates`; `Port.frameRate/setFrameRate`; `Sidebar.buildMain` |
| Render-only 60 | `crates/zakuro-gpu/src/interpolation.rs`, `crates/zakuro-gpu/src/lib.rs` (interpolation on/off, pictures in between), `GameSettings.java:69` (`interpolate`), `crates/zakuro-android/src/settings.rs` |
| Frame generation | `GameSettings.java:70` (`frame_generation`), `android/third_party/lsfg`, `LosslessImport.java` |
| Measuring tools | `crates/zakuro-core/examples/boot.rs` (`ZAKURO_ENHANCE`, `ZAKURO_INTERPOLATE`, `ZAKURO_DUMP_MEM`, `ZAKURO_DUMP_MEM_AT`) |
| Logic patches, if ever | `titles/00040000000E5C00/overrides/*.c` (3dsrecomp overrides), as EmblemDS did with its caves |
