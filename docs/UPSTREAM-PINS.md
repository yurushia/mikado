# Upstream reference pins

The folders here are **unmodified** shallow clones, git-ignored and never edited.
Re-create them with `scripts/fetch-upstream.ps1`, which checks out exactly these commits.
Our own changes never go here. The Android fork lives in `android/` (see `docs/TITLE-INTEGRATION.md`).

| Folder | Repository | Commit | Date | License | Role |
|---|---|---|---|---|---|
| `zakuro` | https://github.com/fearkov/zakuro | `14e5786904727f8438600741e6b74b65be5e9f42` | 2026-11-24 | MIT | 3DS HLE runtime (v0.2.33) |
| `3dsrecomp` | https://github.com/fearkov/3dsrecomp | `d143f2c51834bd89f32c0ac79465f1855d7d6f8e` | 2026-11-24 | MIT (per Cargo.toml `license`; no LICENSE file in repo) | AOT recompiler, ABI 8 / gen 6 |
| `Zakuroishi` | https://github.com/Sekyleky/Zakuroishi | `9c6b1fb9d8bc3b710325b6558d567fedaf378bc0` | 2026-11-26 | MIT | Android frontend (0.7.0) |
| `EmblemDS` | https://github.com/teton-dev/EmblemDS | `d823c692f08ca6935eba91142022e755325250a5` | 2026-12-06 | MIT | Single-purpose Android app, **recommended base** |
| `smt4-recomp` | https://github.com/Invictus-potens/smt4-recomp | `88bb44669d88f2225cb0955301e33acd90fadd39` | 2026-11-23 | MIT | SMT4 USA PC port: overrides, patches, findings |
| `termux-packages` | https://github.com/termux/termux-packages | `577662b074c269d53897d271a495aeb769e7a347` | 2026-12-13 | Apache-2.0 (scripts) | Sparse checkout: `packages/{libllvm,ndk-sysroot,rust}`, `scripts/properties.sh`, `scripts/setup-android-sdk.sh` |

Pins referenced *by* those repos (not cloned separately):

| What | Commit | Referenced from |
|---|---|---|
| 3dsrecomp used by Zakuroishi and EmblemDS | `730fbac3b104a904d1a3d2faab8b3c903fad7a09` (2026-11-14, ABI 8 / gen 6) | `Cargo.toml`, `tools/build-title/Cargo.toml` |
| 3dsrecomp used by smt4-recomp | `c3f21f9` (2026-10-09, ABI 4 / gen 3) | `tools/build/src/main.rs:32` |
| Zakuro used by smt4-recomp | `d49a8680b6a78a9c0dffb22f78e06dde4bd5623e` (v0.2.30) | `Cargo.lock` |
| Zakuro merged into Zakuroishi | `c856685` (v0.2.32) | `README.md` |
| Termux clang/lld/libllvm/libcompiler-rt | `21.1.8-3` aarch64 .debs, SHA-256 in EmblemDS `android/exalt/clang-kit.py:30-42` | EmblemDS |

The `3dsrecomp` clone was deepened to 200 commits to compare the pinned revisions. Its HEAD is unchanged.
