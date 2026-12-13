# Contributing

Thanks for helping. Keep changes small and tested.

- **Build:** see [docs/TOOLCHAIN.md](docs/TOOLCHAIN.md) for Mikado's toolchain and [docs/upstream/development.md](docs/upstream/development.md) for the inherited Zakuroishi notes.
- **Host checks:** run `cargo test --release --workspace` before opening a pull request. CI runs the same.
- **Performance changes ship behind a setting**, off by default until measured, so they can be turned off.
- **Check your work against the title registry:** `python -I android/scripts/gen-titles.py --check`, and `scripts/check-no-game-data.ps1` before every commit.
- **Measurements come from a device** (the AYN Thor is the reference). Host or emulator timings are not evidence; say which device, driver and game.
- **No game data in commits:** no ROMs, `title.so` libraries, firmware, keys, saves or texture packs. Do not commit signing keys.
- **Reports:** open an issue; for security problems see [SECURITY.md](SECURITY.md).
- **License and credit:** contributions are MIT, like the rest of the repository. This project builds on
  [fearkov/zakuro](https://github.com/fearkov/zakuro) (MIT); keep its copyright notice and credit in [LICENSE](LICENSE) and the README.
