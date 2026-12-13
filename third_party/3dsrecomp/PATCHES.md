# 3dsrecomp, patched for Mikado

[3dsrecomp](https://github.com/fearkov/3dsrecomp) (MIT, per its `Cargo.toml`) at commit
`730fbac3b104a904d1a3d2faab8b3c903fad7a09`, the revision Zakuroishi and EmblemDS pin. Its tracked files were copied
unchanged, except `.github/`, then patched. The workspace `Cargo.toml` uses this copy for every crate that names the git
source (`[patch."https://github.com/fearkov/3dsrecomp"]`).

## Patch: compile memory on Android (`src/compile.rs`)

**Symptom.** On an AYN Thor, setting up Shin Megami Tensei IV: Apocalypse ended with the app killed for memory midway
through compiling (log 2026-12-13 14:08). One clang process passed 3.1 GB mapped, and Scudo reported each small size
class exhausted in turn.

**Cause.**
- `spare_memory()` read `/proc/meminfo` only under `target_os = "linux"`. On Android `target_os` is `"android"`, so it
  returned `None`.
- With no budget, `objects()` started one compiler per core (8 on a Snapdragon 8 Gen 2), the biggest files first.
- SMT IV's 141 files fit; Apocalypse's 207 did not. Upstream HEAD `d143f2c` has the same code.

**Change.**
1. `spare_memory()` reads `/proc/meminfo` on Android too, so compiles start only while their estimate fits in
   `MemAvailable` minus the 1 GB reserve.
2. `MEMORY_PER_BYTE` is 1400 on Android (600 elsewhere, unchanged). 1400 comes from the device log: over 3.1 GB for a
   file of at most 2.2 MB, against 1.4 GB for the largest file with NDK clang on Windows.

**Not changed:** code generation, compiler flags, the generated C, and the library ABI (`recomp_abi` 8, generation 6).
Only how many compilers run at once on Android.

**Upstream.** Worth reporting to fearkov/3dsrecomp. Once fixed there, drop this copy and the `[patch]` entry.

## Patch 2: files with a giant function compile without optimization (`src/compile.rs`)

**Symptom.** With patch 1 the app was still killed for memory (log 2026-12-13 14:41): about two compilers ran, and
one passed 4.8 GB mapped within 5 seconds, still climbing.

**Cause.** A compiler's memory follows the largest single function in a file, not the file's size. Measured with clang
18 on Windows (the NDK's), on the C Android generates for Apocalypse:

| File | Largest function | Peak at -O2 |
|---|---|---|
| code069 | 2.12 MB | 1.39 GB (219 s) |
| code067 | 1.78 MB | 1.12 GB |
| code075 | 1.13 MB | 0.56 GB |
| code053 | 1.09 MB | 0.51 GB |

Same-size files differ threefold. A function can't be split across files, and clang 21 on the Thor needed several times
more than clang 18 did.

**Measured options on code069:** `-O2` 1,375 MB 219 s; `-O1` 962 MB 167 s; `-Os` 1,373 MB 249 s; **`-O0` 677 MB 6 s**
(object code about 3 times larger and slower).

**Change.**
1. Files with a function of 1,000,000 bytes of C or more are compiled with `-O0` (4 of Apocalypse's 211 files).
2. Every file's memory estimate is its largest function times 3000 (`-O2`) or 1400 (`-O0`), or the file times 1400 if that
   is more, instead of the file times 1400. About four times the clang 18 figures, because the device is that much hungrier.
3. The scheduler logs its plan and each file it starts (`3dsrecomp: compiling code069.c: ... -O0 ...`), and any compiler
   that ends badly, so the next device log shows the exact file.

Off Android, nothing changes (`plan()` returns upstream's file size times 600 and no `-O0`).
**Not verified:** clang 21 on a device. The factors are estimates; the log lines will correct them.

## Patch 3: text patches to generated code (`src/patches.rs`, `build.rs`, `main.rs`)

Some things a title does happen in the middle of a function, where no override can stand. smt4-recomp's build tool
(`tools/build/src/patch.rs`, MIT, Invictus-potens) solved that for one title by editing the generated C at an anchor:
the instruction comment 3dsrecomp writes before each instruction, with its address and opcode.

Mikado needs it inside the on-device build, so it is general here:
- `patches.rs`: parses patch files (`patch`, `anchor`, `old`, `new`, `decl` lines, `---` between patches), finds each
  patch's one file by its anchor, replaces `old` (which must occur exactly once before the next instruction comment),
  adds the declarations before the file's first function, does nothing if a patch is already in, and writes nothing
  unless every patch applies. 5 tests.
- `build.rs`: `Options::patches`, a file or folder, applied between generating the C and compiling it.
- `main.rs`: `3dsrecomp build <rom> <dir> --patches <file or dir>`.

A patch for other code fails loudly instead of patching the wrong place. Titles ship patches in
`android/titles/<id>/patches/*.patch`; SMT IV's is `smt4.patch`. Nothing changes for a build with no patches.

## Patch 4: object cache (`src/compile.rs`, `build.rs`, `main.rs`)

A build that is killed (Android ended Mikado for memory twice while it compiled Apocalypse) used to start over, and a
rebuild after a change to one override recompiled every file. Compiled objects are now kept between builds:

- `ObjectCache { dir }`, `Options::object_cache`, CLI `--cache <dir>`, `compile::compile_with` and `objects_with`.
  The plain `compile` and `objects` do what they did.
- A file's key is 128 bits from hashes of the compiler's identity (its `--version` text and size, and the arguments it is
  always given less the paths among them), the flags that decide its output (including `-O0` for a giant-function file),
  and the file's C. Another compiler, other flags or any change to the C is a new key.
- A hit is a **copy** into the build folder, never a link: a file sharing storage with the cache would change the cache
  when anything wrote to it (a test caught this). A miss compiles, then stores the object under a temporary name and
  renames it, so a build killed in the middle never leaves half an object that looks whole.
- When the objects of a build are all in hand, everything in the cache that is not one of them (older objects and
  half-written ones) is removed, so the folder is the size of one build's objects, not a growing history.
- Tests: key sensitivity and the cache's store, restore, prune and empty-object rules, 78 in all. Checked on the real
  SMT IV (below).

Mikado keeps it in `files/build-cache/<TITLE_ID>`, which the Storage screen lists and can delete.

## Licence

3dsrecomp declares `license = "MIT"` in its manifest but its repository has no licence file. `LICENSE` here is the MIT
text (the same as Zakuro's, with the repository owner as copyright holder), added by Mikado under that declaration.
