# Notices for SMT IV's ported features

The multipliers, Easy Recruit and the Law/Chaos alignment display for Shin Megami Tensei IV are ported from
**smt4-recomp** (<https://github.com/Invictus-potens/smt4-recomp>, commit `88bb446`), which found where in the game each
hook goes and played them for 15+ hours. These files are derived from its work:

| Here | From smt4-recomp |
|---|---|
| `overrides/multipliers.c` | `overrides/multipliers.c` (control bytes, hook addresses, the logic) |
| `overrides/recruit.c` | `overrides/recruit.c` (the talk debug table) |
| `patches/smt4.patch` | `tools/build/src/patch.rs` (the three patch sites and their anchors; widescreen's two are not used) |
| `crates/zakuro-android/src/overlays/smt4_alignment.rs` | `src/alignment.rs` (the addresses, thresholds and wording) |
| `third_party/3dsrecomp/src/patches.rs` | the patch-application logic of `tools/build/src/patch.rs`, made general |

What changed for Mikado is listed in each file's header: they build against 3dsrecomp's interface version 8, the
settings come from Mikado's menu, the host logging hook is gone, and the alignment is drawn by the Android frontend.
smt4-recomp's `docs/MULTIPLIERS.md`, `docs/RECRUIT.md` and `docs/ALIGNMENT.md` explain how each hook was found.

Its licence:

```
MIT License

Copyright (c) 2026 felip

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
