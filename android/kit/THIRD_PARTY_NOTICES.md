# Mikado third-party notices

Mikado contains no game files, firmware or keys. Everything taken from a game (its code, its pictures for the game
list) is built or read on the player's device from the player's own decrypted copy.

| Component | Where | License |
| --- | --- | --- |
| [Zakuro](https://github.com/fearkov/zakuro) | the emulator runtime | MIT |
| [Zakuroishi](https://github.com/Sekyleky/Zakuroishi) | the Android frontend Mikado is built from | MIT |
| [EmblemDS](https://github.com/teton-dev/EmblemDS) (d823c69) | the single-purpose app and on-device setup Mikado is built from | MIT |
| [3dsrecomp](https://github.com/fearkov/3dsrecomp) (730fbac) | recompiles the game's code on the device | MIT |
| [smt4-recomp](https://github.com/Invictus-potens/smt4-recomp) (88bb446) | the Shin Megami Tensei IV multipliers, Easy Recruit and alignment display are ported from it (`titles/00040000000E5C00/`, `crates/zakuro-android/src/overlays/`; see `titles/00040000000E5C00/NOTICE.md`) | MIT |
| [Fire Emblem: Awakening recompilation project](https://github.com/Zelkin1/fe-awakening-recomp) 1.0.17 | LZ10/LZ11 decompression (`crates/titles/src/lz.rs`; see `crates/titles/NOTICE.md`) | MIT |
| [LLVM/Clang and LLD](https://llvm.org) 21.1.8, built for Android by [Termux](https://github.com/termux/termux-packages) | the on-device compiler (`lib/arm64-v8a/libmikado-clang.so`, `libmikado-ld-.so`, `libLLVM.so`, `libclang-cpp.so`, `libc++_shared.so`, clang's headers and builtins in `assets/clang-kit.zip`) | Apache-2.0 with LLVM exceptions (`assets/licenses/LLVM.txt`) |
| Android NDK r27c (27.2.12479018) sysroot (C headers, crt objects, libc/libm/libdl stubs, libunwind) | `assets/clang-kit.zip` | Apache-2.0 and BSD-style (AOSP), Apache-2.0 with LLVM exceptions (libunwind) |
| [libffi](https://github.com/libffi/libffi) 3.8.3 | `libffi.so` | MIT |
| [zlib](https://zlib.net) 1.4 | `libz_1.so` (renamed from libz.so.1) | zlib |
| [Zstandard](https://github.com/facebook/zstd) 1.6.0 | `libzstd_1.so` (renamed from libzstd.so.1) | BSD-3-Clause |
| [libxml2](https://gitlab.gnome.org/GNOME/libxml2) 2.15.4 | `libxml2_16.so` (renamed from libxml2.so.16) | MIT |
| [GNU libiconv](https://www.gnu.org/software/libiconv/) 1.19.1 | `libiconv.so`, `libcharset.so` | LGPL-2.1-or-later |
| [libandroid-glob](https://github.com/termux/termux-packages/tree/master/packages/libandroid-glob) 0.6 | `libandroid-glob.so` | BSD-3-Clause |
| [libadrenotools](https://github.com/bylaws/libadrenotools) | custom GPU driver loading (`libadrenotools.so` and its hooks) | BSD-2-Clause (`assets/licenses/ADRENOTOOLS.txt`, `LINKERNSBYPASS.txt`) |
| lsfg-vk bridge | frame generation (`liblsfg_bridge.so`) | MIT (`assets/licenses/LSFG.txt`) |
| [FFmpeg](https://ffmpeg.org) 7.1.1 (only in builds made with `-FFmpeg`) | HD movie import's video decoding: `libavformat.so`, `libavcodec.so`, `libavfilter.so`, `libswscale.so`, `libavutil.so` (used through `libmikado_ffmpeg.so`, `crates/zakuro-android/ffmpeg/hdmovies.c`, MIT) | LGPL-2.1-or-later (`assets/licenses/FFMPEG.txt`) |

The compiler's libraries are Termux's packages (`android/kit/clang-kit.py` lists them with their SHA-256), unchanged
except that the library names `libz.so.1`, `libzstd.so.1` and `libxml2.so.16` are rewritten, where files name them, to
names of the same length, because Android installs only `lib*.so` files from an app.

GNU libiconv is under the LGPL: it is shipped as its own shared libraries, unmodified, which can be replaced. Its
source is at <https://ftp.gnu.org/pub/gnu/libiconv/libiconv-1.19.1.tar.gz>, and Termux's build recipe at
<https://github.com/termux/termux-packages/tree/master/packages/libiconv>.

FFmpeg is under the LGPL: its libraries are shipped as their own shared libraries, built unmodified from
<https://ffmpeg.org/releases/ffmpeg-7.1.1.tar.xz> by `android/scripts/build-ffmpeg.sh` (which gives the configure
options), and can be replaced. Mikado ships no video.

Each Rust crate Mikado links keeps its own license; `Cargo.lock` lists them.

The game picker's cartridge is based on "3DS Cartridge"
(<https://sketchfab.com/3d-models/3ds-cartridge-e075af04a56f4d31bbd7d92365f1d8fc>) by SGLilac
(<https://sketchfab.com/SGLilac>), licensed under CC BY 4.0 (<http://creativecommons.org/licenses/by/4.0/>). Changed:
converted to a mesh by `android/kit/cart3ds.py`, and the model's sample label and back stamp are painted over; each
game's label is drawn from the player's own copy of the game. `assets/licenses/3DS-CARTRIDGE-MODEL.txt` repeats this
credit.

Mikado is an unofficial project, not affiliated with or endorsed by Atlus, SEGA or Nintendo. Shin Megami Tensei is a
trademark of its owner. The app's icon and colours are Mikado's own; no logo or artwork from any game is included.
