# local/ (never committed)

Everything here except this README is git-ignored. Keep game data, builds and
test captures here, never anywhere else in the repository.

| Folder | Put here |
|---|---|
| `game/` | Your own decrypted dump (or a link to it); decrypted update/DLC CIAs if you have them |
| `build/` | 3dsrecomp output (generated C, `title.so`), APK builds |
| `test-data/` | Test run records: logcat, screenshots, settings exports, hashes |
| `saves/` | Save backups pulled from the device |
| `signing/` | Your own APK signing keystore (create it yourself; never commit) |

The folders are created as you need them; only this README is in the repository. Your game dump may live anywhere
outside the repository (the setup copies what it needs). The app needs a decrypted (NCCH NoCrypto) `.3ds`/`.cci`; an
update or DLC `.cia` with encrypted partitions can't be used as it is. `scripts/check-no-game-data.ps1` fails if
game data, keys, generated code or a title library turns up outside `local/` and `upstream/`.
