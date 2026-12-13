# Setup and rebuild optimizations (2026-12-13)

Four changes to the on-device build, from the optimization list. **Built and tested on a PC; the author has since used the APK on an AYN Thor Pro, but these changes have not been measured there individually.**
Uncommitted in the fork (`android/`, branch `smt4`).

## 1. Resumable compile and 4. incremental rebuilds: one object cache

A setup killed for memory used to start from nothing, and any change to an override, patch or mod recompiled all 145
(SMT IV) or 211 (Apocalypse) files. The compiled objects are now kept in `files/build-cache/<TITLE_ID>`, keyed by the C
they came from, the flags and the compiler (see `third_party/3dsrecomp/PATCHES.md`, patch 4).

| Situation | What happens |
|---|---|
| Setup killed or stopped, then run again | The files that had finished are copied back from the cache; only the rest compile |
| Rebuild after a mod or an override or patch change | Only the files whose C changed compile; the rest come from the cache |
| Set up again with nothing changed | Every file comes from the cache; only the link runs |
| App update with a different compiler | A new key for every file, so a full compile (safe, not stale) |

**Measured on SMT IV on the PC** (the fork's 3dsrecomp with SMT IV's overrides and patches, gcc, other builds running
at the same time so the times are rough):

| Build | Time | Cache |
|---|---|---|
| First (empty cache) | 240 s | 145 objects stored |
| Second, nothing changed | **8 s** | all 145 reused |
| One override file changed (a comment) | **9 s** | one compiled again, 145 kept |
| Changed back | 9 s | the same |

The cache holds one build's objects (about the size of the library, roughly 100-150 MB per title). The game's page has a
**Free up space** button that lists it as "Build cache: <game>" with its size, together with any old imports; deleting it
only makes the next setup or rebuild slower. The game does not need it. It is not part of the game's saves and is not
removed with them. (This button replaces the Storage screen of the Zakuroishi library app, which Mikado no longer has.)

**Not covered.** The first-time setup copies the game file from where you picked it before building, so a killed setup
still repeats that copy. Rebuilds use the installed copy and don't. The first build after installing an app update with a
new compiler is a full one.

## 2. Pre-checks before a setup or rebuild

`SetupPrecheck` (Java) runs before the compile starts, and refuses with a reason instead of letting Android end the app
at the end of the longest files:

| Check | Stops when | Otherwise |
|---|---|---|
| Free memory (`ActivityManager.availMem`) | under 1 GB: "close other apps, including a game left open" | under 3 GB: a note, "memory is tight" |
| Battery | not charging and under 25% | not charging: a note, "keep the charger connected" |
| Free storage | below **1.5 GB** (it was 1 GB; the cache and the library's two copies need the room) | |

An unreadable value is never held against the player. The thresholds are my estimates, not measurements on a device:
the memory floor is the least a single compiler plausibly needs, and a device that has less than 3 GB free works
slowly rather than failing. `SetupPrecheckCheck` covers the rules (13 checks). A game left open is already closed by the
build itself.

## 3. The giant-function files

Apocalypse's four files with a function of 1 MB or more of C compile with `-O0` (see patch 2). I measured whether a
lighter-than-`-O2` level that still optimizes would do better, on the largest file (clang 18 on the PC; the device's
clang 21 uses several times as much):

| Setting | Peak memory | Time | Object size |
|---|---|---|---|
| `-O2` | 1,375 MB | 219 s | 1.1 MB |
| `-O1` | 962 MB | 167 s | 1.1 MB |
| `-Og` | 960 MB | 181 s | 1.1 MB |
| `-O1 -fno-inline` | 944 MB | 332 s | 1.1 MB |
| `-Os` | 1,373 MB | 249 s | 1.1 MB |
| **`-O0`** | **677 MB** | **6 s** | **3.5 MB** |
| `-O0` with no unwind tables | 687 MB | 9 s | 3.5 MB |

Any optimizing level costs 160-330 s and most of the memory for that one function; only `-O0` is cheap. **So the
giant files stay at `-O0`**; nothing between exists. What this costs in play (the code of those four files is about
three times larger and slower) is **unmeasured**: it needs an on-device run of Apocalypse with the performance monitor.
If a hot function turns out to be among them, the cache now makes trying another build cheap.

## Device test procedure

1. **Cache and resume.** Set up Apocalypse (or SMT IV). Mid-compile, swipe Mikado away from Recent apps (or use Stop),
   then set up again: the log (Cathedral → Save diagnostic log) should say `N of 211 files came from the object cache`
   with N more than 0, and the second run should take less time than the first.
2. **Incremental.** After a successful setup, change nothing and use Set up the game again: the log should say all files
   came from the cache and the build should take a short time (the link and install).
3. **Free up space.** On the game's page: "Build cache: <game>" is listed with its size. Delete it and set up again: a full
   compile.
4. **Pre-checks.** Unplug the charger: a note "Keep the charger connected" should show while it builds. With a battery
   under 25% and no charger it should refuse. With many apps open (under 1 GB free) it should refuse.
5. **Both titles.** Set up both; each has its own cache folder and neither disturbs the other.

## Files

In the fork (`android/`): `third_party/3dsrecomp/src/{compile,build,main}.rs` and `PATCHES.md`;
`crates/zakuro-android/src/setup.rs`; `android/app/.../TitleSetup.java` (cache directory, free-space figure, the
pre-check call), `SetupPrecheck.java` (new), `StorageDialog.java` and `TitleHome.java` (the Free up space list); `android/app/tests/SetupPrecheckCheck.java` (new).
